use crate::compress::{finalize_compression, BatchProgress, ItemCompressionResult};
use crate::Settings;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Clone, Copy)]
enum DecodeMode {
    /// Fastest: full zero-copy GPU VRAM decode -> encode (D3D11VA for AMD, CUDA for NVIDIA, QSV for Intel)
    ZeroCopyGpu,
    /// Fast fallback: GPU hardware decode -> NV12 -> GPU encode
    HwDecodeNv12,
    /// Safe fallback: CPU decode + AAC audio re-encode -> GPU/CPU encode
    SoftwareDecodeAac,
}

async fn probe_duration_secs(source: &Path) -> Option<f64> {
    let ffprobe_bin = crate::system::resolve_binary("ffprobe")
        .unwrap_or_else(|| PathBuf::from("ffprobe"));
    let mut cmd = Command::new(ffprobe_bin);
    cmd.kill_on_drop(true);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
        ])
        .arg(source)
        .output()
        .await
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    text.trim().parse::<f64>().ok().filter(|d| *d > 0.0)
}

/// Maps the UI quality scale (22=High, 26=Balanced, 30=Compact) to AV1 AMF's 0..255 CQP scale.
fn map_av1_amf_qp(ui_quality: u32) -> u32 {
    match ui_quality {
        q if q <= 22 => 105,
        q if q <= 26 => 125,
        _ => 145,
    }
}

fn make_part_mp4_path(target: &Path) -> PathBuf {
    let stem = target
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!("{}.part.mp4", stem))
}

fn build_ffmpeg_command(
    ffmpeg_bin: &Path,
    source: &Path,
    target: &Path,
    settings: &Settings,
    mode: DecodeMode,
) -> Command {
    let mut cmd = Command::new(ffmpeg_bin);
    cmd.kill_on_drop(true);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    cmd.arg("-y").arg("-hide_banner");

    let codec = settings.video_codec.as_str();
    let is_amf = codec.contains("amf");
    let is_nvenc = codec.contains("nvenc");
    let is_qsv = codec.contains("qsv");

    // 1. Hardware decode setup per vendor
    if is_amf {
        match mode {
            DecodeMode::ZeroCopyGpu => {
                cmd.arg("-hwaccel")
                    .arg("d3d11va")
                    .arg("-hwaccel_output_format")
                    .arg("d3d11")
                    .arg("-extra_hw_frames")
                    .arg("24")
                    .arg("-threads")
                    .arg("1");
            }
            DecodeMode::HwDecodeNv12 => {
                cmd.arg("-hwaccel").arg("d3d11va");
            }
            DecodeMode::SoftwareDecodeAac => {}
        }
    } else if is_nvenc {
        match mode {
            DecodeMode::ZeroCopyGpu => {
                cmd.arg("-hwaccel")
                    .arg("cuda")
                    .arg("-hwaccel_output_format")
                    .arg("cuda")
                    .arg("-extra_hw_frames")
                    .arg("16");
            }
            DecodeMode::HwDecodeNv12 => {
                cmd.arg("-hwaccel").arg("cuda");
            }
            DecodeMode::SoftwareDecodeAac => {}
        }
    } else if is_qsv {
        match mode {
            DecodeMode::ZeroCopyGpu => {
                cmd.arg("-hwaccel")
                    .arg("qsv")
                    .arg("-hwaccel_output_format")
                    .arg("qsv")
                    .arg("-extra_hw_frames")
                    .arg("16");
            }
            DecodeMode::HwDecodeNv12 => {
                cmd.arg("-hwaccel").arg("d3d11va");
            }
            DecodeMode::SoftwareDecodeAac => {}
        }
    }

    cmd.arg("-i")
        .arg(source)
        .arg("-map")
        .arg("0:v:0")
        .arg("-map")
        .arg("0:a?");

    // Critical for OBS full-range `yuvj420p(pc)` recordings on AMD D3D11 zero-copy surfaces
    if is_amf && matches!(mode, DecodeMode::ZeroCopyGpu) {
        cmd.arg("-vf").arg("setparams=range=tv");
    }

    cmd.arg("-c:v").arg(codec);

    // 2. Encoder quality / rate-control setup per vendor
    if codec == "av1_amf" {
        let av1_qp = map_av1_amf_qp(settings.video_quality).to_string();
        cmd.arg("-usage")
            .arg("transcoding")
            .arg("-quality")
            .arg("speed")
            .arg("-rc")
            .arg("cqp")
            .arg("-qp_i")
            .arg(&av1_qp)
            .arg("-qp_p")
            .arg(&av1_qp);
    } else if is_amf {
        let qp = settings.video_quality.to_string();
        let quality_preset = if codec == "hevc_amf" {
            "balanced"
        } else {
            "speed"
        };
        cmd.arg("-usage")
            .arg("transcoding")
            .arg("-quality")
            .arg(quality_preset)
            .arg("-rc")
            .arg("cqp")
            .arg("-qp_i")
            .arg(&qp)
            .arg("-qp_p")
            .arg(&qp);
    } else if is_nvenc {
        // NVIDIA NVENC (AV1 / HEVC / H.264): constant quality VBR (`-rc vbr -cq <0..51> -b:v 0`)
        let cq = settings.video_quality.to_string();
        cmd.arg("-preset")
            .arg("p4")
            .arg("-rc")
            .arg("vbr")
            .arg("-cq")
            .arg(&cq)
            .arg("-b:v")
            .arg("0");
    } else if is_qsv {
        // Intel Quick Sync Video (AV1 / HEVC / H.264): `-global_quality <0..51>`
        let gq = settings.video_quality.to_string();
        cmd.arg("-preset")
            .arg("medium")
            .arg("-global_quality")
            .arg(&gq);
    } else {
        // CPU libx265: use `-x265-params pools=<N>` to safely support 16-32+ CPU threads
        let crf = settings.video_quality.to_string();
        cmd.arg("-crf")
            .arg(&crf)
            .arg("-preset")
            .arg("medium")
            .arg("-x265-params")
            .arg(format!("pools={}", settings.threads.max(1)));
    }

    if matches!(mode, DecodeMode::SoftwareDecodeAac) {
        cmd.arg("-c:a").arg("aac").arg("-b:a").arg("192k");
    } else {
        cmd.arg("-c:a").arg("copy");
    }

    cmd.arg("-progress")
        .arg("pipe:1")
        .arg("-nostats")
        .arg(target);

    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    cmd
}

async fn run_ffmpeg_once(
    app: &AppHandle,
    ffmpeg_bin: &Path,
    source: &Path,
    target: &Path,
    orig_size: u64,
    duration_secs: Option<f64>,
    settings: &Settings,
    batch: &BatchProgress,
    display_label: &str,
    mode: DecodeMode,
) -> Result<(), String> {
    if batch.cancel_flag.load(Ordering::Relaxed) {
        return Err("Komprese zrušena uživatelem".to_string());
    }

    let mut cmd = build_ffmpeg_command(ffmpeg_bin, source, target, settings, mode);

    let mut child = cmd.spawn().map_err(|e| {
        format!(
            "FFmpeg nenalezen. Použij tlačítko 'Automaticky doinstalovat FFmpeg' nahoře: {}",
            e
        )
    })?;

    let child_pid = child.id();
    if let Some(pid) = child_pid {
        if let Ok(mut pids) = batch.active_pids.lock() {
            pids.insert(pid);
        }
        crate::apply_pid_priority(pid, batch.bg_priority.load(Ordering::Relaxed));
        if batch.cancel_flag.load(Ordering::Relaxed) {
            let _ = child.kill().await;
            crate::kill_pid(pid);
        }
    }

    let stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();

    let stderr_handle = tokio::spawn(async move {
        let mut buf = String::new();
        let _ = stderr.read_to_string(&mut buf).await;
        buf
    });

    let mut reader = BufReader::new(stdout).lines();
    let mut last_push = Instant::now();
    let mut last_out_secs = 0.0f64;
    let mut live_total_size: u64 = 0;
    let mut user_cancelled = false;

    let codec_tag = if crate::system::is_gpu_codec(&settings.video_codec) {
        let mode_suffix = match mode {
            DecodeMode::ZeroCopyGpu => {
                if settings.video_codec.contains("amf") {
                    " D3D11"
                } else if settings.video_codec.contains("nvenc") {
                    " CUDA"
                } else {
                    " QSV"
                }
            }
            DecodeMode::HwDecodeNv12 => " HW",
            DecodeMode::SoftwareDecodeAac => "",
        };
        format!("GPU {}{}", settings.video_codec, mode_suffix)
    } else {
        format!("CPU {}", settings.video_codec)
    };
    let worker_label = format!("[{}] {}", codec_tag, display_label);

    loop {
        if batch.cancel_flag.load(Ordering::Relaxed) {
            user_cancelled = true;
            let _ = child.kill().await;
            break;
        }

        let next_line = tokio::time::timeout(Duration::from_millis(250), reader.next_line()).await;
        let line = match next_line {
            Ok(Ok(Some(l))) => l,
            Ok(Ok(None)) => break,
            Ok(Err(_)) => break,
            Err(_) => continue,
        };

        if let Some(raw_sz) = line.strip_prefix("total_size=") {
            if let Ok(sz) = raw_sz.trim().parse::<u64>() {
                live_total_size = sz;
            }
            continue;
        }

        if let Some(raw_us) = line
            .strip_prefix("out_time_us=")
            .or_else(|| line.strip_prefix("out_time_ms="))
        {
            if let Ok(us) = raw_us.trim().parse::<f64>() {
                if us >= 0.0 {
                    last_out_secs = us / 1_000_000.0;
                }
            }

            let now = Instant::now();
            if now.duration_since(last_push).as_millis() >= 180 {
                let current_out_size = if live_total_size > 0 {
                    live_total_size
                } else {
                    std::fs::metadata(target).map(|m| m.len()).unwrap_or(0)
                };

                let est_input_processed = if let Some(dur) = duration_secs {
                    let frac = (last_out_secs / dur).clamp(0.0, 0.995);
                    (orig_size as f64 * frac) as u64
                } else {
                    current_out_size.min(orig_size)
                };

                if let Ok(mut state) = batch.telemetry.lock() {
                    state.report_worker(
                        app,
                        batch.worker_id,
                        est_input_processed,
                        current_out_size,
                        worker_label.clone(),
                        false,
                    );
                }
                last_push = now;
            }
        }
    }

    let status = child.wait().await.map_err(|e| e.to_string())?;
    if let Some(pid) = child_pid {
        if let Ok(mut pids) = batch.active_pids.lock() {
            pids.remove(&pid);
        }
    }
    let stderr_text = stderr_handle.await.unwrap_or_default();

    if user_cancelled || batch.cancel_flag.load(Ordering::Relaxed) {
        return Err("Komprese zrušena uživatelem".to_string());
    }

    let pool_error = stderr_text.contains("Failed to allocate a d3d11")
        || stderr_text.contains("Error submitting packet to decoder");
    let truncated = if let Some(dur) = duration_secs {
        dur > 2.0 && last_out_secs < dur * 0.92
    } else {
        false
    };

    if !status.success() || pool_error || truncated {
        let last_lines: Vec<&str> = stderr_text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .rev()
            .take(4)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();

        let reason = if pool_error {
            "D3D11 frame pool vyčerpán (přepínám na bezpečný HW režim)".to_string()
        } else if !status.success() && !last_lines.is_empty() {
            last_lines.join(" | ")
        } else if truncated {
            format!(
                "Neúplný výstup ({:.1}s / {:.1}s)",
                last_out_secs,
                duration_secs.unwrap_or(0.0)
            )
        } else {
            "Neznámá chyba FFmpeg".to_string()
        };
        return Err(format!(
            "FFmpeg chyba ({}): {}",
            source.file_name().unwrap_or_default().to_string_lossy(),
            reason
        ));
    }

    Ok(())
}

pub async fn compress_video(
    app: &AppHandle,
    source: &Path,
    settings: &Settings,
    batch: BatchProgress,
    target_override: Option<PathBuf>,
    display_label: Option<String>,
) -> Result<ItemCompressionResult, String> {
    let ffmpeg_bin = crate::system::resolve_binary("ffmpeg").ok_or_else(|| {
        "FFmpeg není nainstalován. Klikni na 'Automaticky doinstalovat FFmpeg' v horní liště."
            .to_string()
    })?;

    let final_target = target_override.unwrap_or_else(|| get_target_path(source, settings));
    if let Some(parent) = final_target.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Nelze vytvořit cílovou složku {}: {}", parent.display(), e))?;
    }
    let part_target = make_part_mp4_path(&final_target);

    let orig_size = std::fs::metadata(source).map(|m| m.len()).unwrap_or(1);
    let duration_secs = probe_duration_secs(source).await;

    let label = display_label.unwrap_or_else(|| {
        source
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string()
    });

    let modes: &[DecodeMode] = if crate::system::is_gpu_codec(&settings.video_codec) {
        &[
            DecodeMode::ZeroCopyGpu,
            DecodeMode::HwDecodeNv12,
            DecodeMode::SoftwareDecodeAac,
        ]
    } else {
        &[DecodeMode::HwDecodeNv12, DecodeMode::SoftwareDecodeAac]
    };

    let mut last_err = String::new();
    let mut succeeded = false;

    for (attempt_idx, &mode) in modes.iter().enumerate() {
        if batch.cancel_flag.load(Ordering::Relaxed) {
            let _ = std::fs::remove_file(&part_target);
            return Err("Komprese zrušena uživatelem".to_string());
        }

        if attempt_idx > 0 {
            let _ = std::fs::remove_file(&part_target);
            if let Ok(mut state) = batch.telemetry.lock() {
                state.reset_worker(batch.worker_id);
            }
        }

        match run_ffmpeg_once(
            app,
            &ffmpeg_bin,
            source,
            &part_target,
            orig_size,
            duration_secs,
            settings,
            &batch,
            &label,
            mode,
        )
        .await
        {
            Ok(()) => {
                succeeded = true;
                break;
            }
            Err(err) => {
                if batch.cancel_flag.load(Ordering::Relaxed) {
                    let _ = std::fs::remove_file(&part_target);
                    return Err("Komprese zrušena uživatelem".to_string());
                }
                eprintln!("[SmartCompressor] Attempt {} failed: {}", attempt_idx + 1, err);
                last_err = err;
            }
        }
    }

    if !succeeded {
        let _ = std::fs::remove_file(&part_target);
        if let Ok(mut state) = batch.telemetry.lock() {
            state.reset_worker(batch.worker_id);
        }
        return Err(last_err);
    }

    let _ = std::fs::remove_file(&final_target);
    std::fs::rename(&part_target, &final_target).map_err(|e| {
        let _ = std::fs::remove_file(&part_target);
        format!("Nelze uložit finální video {}: {}", final_target.display(), e)
    })?;

    let new_size = std::fs::metadata(&final_target).map(|m| m.len()).unwrap_or(0);

    Ok(finalize_compression(
        app,
        source,
        &final_target,
        orig_size,
        new_size,
        settings,
        &batch,
    ))
}

pub fn get_video_target_in_folder(
    source_file: &Path,
    folder_root: &Path,
    settings: &Settings,
) -> PathBuf {
    let stem = source_file
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    if let Some(ref dir) = settings.target_dir {
        if !dir.is_empty() {
            let root_name = folder_root.file_name().unwrap_or_default();
            let rel_parent = source_file
                .parent()
                .and_then(|p| p.strip_prefix(folder_root).ok())
                .unwrap_or_else(|| Path::new(""));
            return PathBuf::from(dir)
                .join(root_name)
                .join(rel_parent)
                .join(format!("{}.mp4", stem));
        }
    }

    let parent = source_file.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!("{}_compressed.mp4", stem))
}

fn get_target_path(source: &Path, settings: &Settings) -> PathBuf {
    let stem = source
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    if let Some(ref dir) = settings.target_dir {
        if !dir.is_empty() {
            let candidate = PathBuf::from(dir).join(format!("{}.mp4", stem));
            if candidate != source {
                return candidate;
            }
            return PathBuf::from(dir).join(format!("{}_compressed.mp4", stem));
        }
    }

    let parent = source.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!("{}_compressed.mp4", stem))
}
