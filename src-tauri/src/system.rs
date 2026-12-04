use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::task::JoinSet;

/// When the user explicitly clicks Uninstall FFmpeg in the real app, ignore system PATH
/// copies for the current session so the missing-FFmpeg banner & 1-click reinstall flow appear.
static IGNORE_SYSTEM_FFMPEG: AtomicBool = AtomicBool::new(false);

/// Simulation-only in-memory state (used exclusively when built with `--features ffmpeg-sim`).
#[cfg(feature = "ffmpeg-sim")]
static SIM_FFMPEG_INSTALLED: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const FFMPEG_DOWNLOAD_URL: &str =
    "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";

#[derive(Serialize, Clone)]
pub struct DetectedEncoder {
    pub id: String,
    pub label: String,
    pub vendor: String,
    pub recommended: bool,
}

#[derive(Serialize, Clone)]
pub struct SystemCapabilities {
    pub ffmpeg_available: bool,
    pub ffprobe_available: bool,
    pub ffmpeg_path: Option<String>,
    pub gpu_vendor: String,
    pub encoders: Vec<DetectedEncoder>,
    pub recommended_codec: String,
}

#[derive(Serialize, Clone)]
pub struct FfmpegInstallProgress {
    pub percent: f64,
    pub stage: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GpuAdapterInfo {
    pub name: String,
    pub vendor: &'static str,
    pub dedicated_vram_mb: u64,
    pub is_discrete: bool,
}

/// Enumerates hardware GPUs on Windows via `dxgi.dll` (`CreateDXGIFactory1` -> `EnumAdapters1`)
/// to accurately distinguish discrete GPUs (e.g. NVIDIA GTX/RTX, AMD RX, Intel Arc with >= 1.5 GB VRAM)
/// from integrated GPUs (e.g. AMD Radeon(TM) Graphics / Intel UHD with 128-512 MB dedicated VRAM).
#[cfg(target_os = "windows")]
pub fn enumerate_dxgi_gpus() -> Vec<GpuAdapterInfo> {
    use std::ffi::c_void;

    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[repr(C)]
    struct DxgiAdapterDesc1 {
        description: [u16; 128],
        vendor_id: u32,
        device_id: u32,
        sub_sys_id: u32,
        revision: u32,
        dedicated_video_memory: usize,
        dedicated_system_memory: usize,
        shared_system_memory: usize,
        adapter_luid: [u32; 2],
        flags: u32,
    }

    // IID_IDXGIFactory1 = {770aae78-f26f-4dba-a829-253c83d1b387}
    const IID_IDXGIFACTORY1: Guid = Guid {
        data1: 0x770aae78,
        data2: 0xf26f,
        data3: 0x4dba,
        data4: [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87],
    };
    const DXGI_ADAPTER_FLAG_SOFTWARE: u32 = 2;

    #[link(name = "dxgi")]
    extern "system" {
        fn CreateDXGIFactory1(riid: *const Guid, pp_factory: *mut *mut c_void) -> i32;
    }

    let mut result = Vec::new();
    unsafe {
        let mut factory_ptr: *mut c_void = std::ptr::null_mut();
        if CreateDXGIFactory1(&IID_IDXGIFACTORY1, &mut factory_ptr) < 0 || factory_ptr.is_null() {
            return result;
        }

        // COM vtables:
        // IDXGIFactory1: Release = [2], EnumAdapters1 = [12]
        // IDXGIAdapter1: Release = [2], GetDesc1 = [10]
        let factory_vtable = *(factory_ptr as *const *const *const c_void);
        let enum_adapters1: extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
            std::mem::transmute(*factory_vtable.add(12));
        let release_factory: extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*factory_vtable.add(2));

        for idx in 0..16u32 {
            let mut adapter_ptr: *mut c_void = std::ptr::null_mut();
            let hr = enum_adapters1(factory_ptr, idx, &mut adapter_ptr);
            if hr < 0 || adapter_ptr.is_null() {
                break;
            }

            let adapter_vtable = *(adapter_ptr as *const *const *const c_void);
            let get_desc1: extern "system" fn(*mut c_void, *mut DxgiAdapterDesc1) -> i32 =
                std::mem::transmute(*adapter_vtable.add(10));
            let release_adapter: extern "system" fn(*mut c_void) -> u32 =
                std::mem::transmute(*adapter_vtable.add(2));

            let mut desc: DxgiAdapterDesc1 = std::mem::zeroed();
            if get_desc1(adapter_ptr, &mut desc) >= 0 && (desc.flags & DXGI_ADAPTER_FLAG_SOFTWARE) == 0
            {
                let nul_pos = desc
                    .description
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(desc.description.len());
                let name = String::from_utf16_lossy(&desc.description[..nul_pos])
                    .trim()
                    .to_string();

                let vendor = match desc.vendor_id {
                    0x10DE => "NVIDIA",
                    0x1002 => "AMD",
                    0x8086 => "Intel",
                    _ => "Other",
                };

                let vram_mb = (desc.dedicated_video_memory as u64) / (1024 * 1024);
                let lower = name.to_lowercase();
                let looks_integrated = lower.contains("uhd graphics")
                    || lower.contains("hd graphics")
                    || lower.contains("iris")
                    || lower == "amd radeon(tm) graphics"
                    || lower == "amd radeon graphics"
                    || lower.contains("vega 8")
                    || lower.contains("vega 7")
                    || lower.contains("vega 6");
                let is_discrete = vram_mb >= 1536 && !looks_integrated;

                if vendor != "Other" {
                    result.push(GpuAdapterInfo {
                        name,
                        vendor,
                        dedicated_vram_mb: vram_mb,
                        is_discrete,
                    });
                }
            }

            release_adapter(adapter_ptr);
        }

        release_factory(factory_ptr);
    }

    result
}

#[cfg(not(target_os = "windows"))]
pub fn enumerate_dxgi_gpus() -> Vec<GpuAdapterInfo> {
    Vec::new()
}

pub fn local_ffmpeg_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("SmartCompressor").join("ffmpeg"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|p| p.join(".local").join("share").join("SmartCompressor").join("ffmpeg"))
    }
}

fn find_exe_recursive(dir: &Path, exe_name: &str, depth: usize) -> Option<PathBuf> {
    if depth == 0 || !dir.exists() {
        return None;
    }
    let direct = dir.join(exe_name);
    if direct.is_file() {
        return Some(direct);
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = find_exe_recursive(&path, exe_name, depth - 1) {
                    return Some(found);
                }
            }
        }
    }
    None
}

/// Resolves `ffmpeg` or `ffprobe` from SmartCompressor's managed local folder,
/// executable directory, or system `PATH`.
pub fn resolve_binary(name: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let file_name = if name.ends_with(".exe") {
        name.to_string()
    } else {
        format!("{}.exe", name)
    };
    #[cfg(not(target_os = "windows"))]
    let file_name = name.to_string();

    if let Some(base) = local_ffmpeg_dir() {
        let bin_candidate = base.join("bin").join(&file_name);
        if bin_candidate.is_file() {
            return Some(bin_candidate);
        }
        if let Some(found) = find_exe_recursive(&base, &file_name, 3) {
            return Some(found);
        }
    }

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let local = exe_dir.join(&file_name);
            if local.is_file() {
                return Some(local);
            }
            let local_bin = exe_dir.join("bin").join(&file_name);
            if local_bin.is_file() {
                return Some(local_bin);
            }
        }
    }

    if IGNORE_SYSTEM_FFMPEG.load(Ordering::Relaxed) {
        return None;
    }

    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(&file_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}

pub fn is_gpu_codec(codec: &str) -> bool {
    codec.contains("amf") || codec.contains("nvenc") || codec.contains("qsv")
}

struct CandidateMeta {
    id: &'static str,
    label: &'static str,
    vendor: &'static str,
    codec_priority: u8, // 1 = AV1, 2 = HEVC, 3 = H.264
}

const GPU_CANDIDATES: &[CandidateMeta] = &[
    CandidateMeta {
        id: "av1_amf",
        label: "AV1 (AMD AMF GPU)",
        vendor: "AMD",
        codec_priority: 1,
    },
    CandidateMeta {
        id: "av1_nvenc",
        label: "AV1 (NVIDIA NVENC GPU)",
        vendor: "NVIDIA",
        codec_priority: 1,
    },
    CandidateMeta {
        id: "av1_qsv",
        label: "AV1 (Intel QSV GPU)",
        vendor: "Intel",
        codec_priority: 1,
    },
    CandidateMeta {
        id: "hevc_amf",
        label: "HEVC (AMD AMF GPU)",
        vendor: "AMD",
        codec_priority: 2,
    },
    CandidateMeta {
        id: "hevc_nvenc",
        label: "HEVC (NVIDIA NVENC GPU)",
        vendor: "NVIDIA",
        codec_priority: 2,
    },
    CandidateMeta {
        id: "hevc_qsv",
        label: "HEVC (Intel QSV GPU)",
        vendor: "Intel",
        codec_priority: 2,
    },
    CandidateMeta {
        id: "h264_amf",
        label: "H.264 (AMD AMF GPU)",
        vendor: "AMD",
        codec_priority: 3,
    },
    CandidateMeta {
        id: "h264_nvenc",
        label: "H.264 (NVIDIA NVENC GPU)",
        vendor: "NVIDIA",
        codec_priority: 3,
    },
    CandidateMeta {
        id: "h264_qsv",
        label: "H.264 (Intel QSV GPU)",
        vendor: "Intel",
        codec_priority: 3,
    },
];

async fn probe_single_encoder(ffmpeg_bin: PathBuf, encoder_id: &'static str) -> bool {
    let mut cmd = Command::new(&ffmpeg_bin);
    cmd.kill_on_drop(true);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=black:s=256x256:r=30:d=0.05",
        "-frames:v",
        "1",
        "-c:v",
        encoder_id,
        "-f",
        "null",
        "-",
    ])
    .stdout(Stdio::null())
    .stderr(Stdio::null());

    match tokio::time::timeout(Duration::from_secs(6), cmd.status()).await {
        Ok(Ok(status)) => status.success(),
        _ => false,
    }
}

#[allow(unreachable_code)]
pub async fn detect_system_capabilities() -> SystemCapabilities {
    // Inspect physical GPUs via DXGI so discrete cards always outrank integrated GPUs
    let gpus = enumerate_dxgi_gpus();
    let mut vendor_rank: HashMap<&'static str, (bool, u64)> = HashMap::new();
    for g in &gpus {
        println!(
            "[SmartCompressor] DXGI GPU: {} | vendor={} | vram={} MB | discrete={}",
            g.name, g.vendor, g.dedicated_vram_mb, g.is_discrete
        );
        let entry = vendor_rank.entry(g.vendor).or_insert((false, 0));
        if g.is_discrete {
            entry.0 = true;
        }
        if g.dedicated_vram_mb > entry.1 {
            entry.1 = g.dedicated_vram_mb;
        }
    }

    let cpu_fallback = DetectedEncoder {
        id: "libx265".to_string(),
        label: "CPU (x265)".to_string(),
        vendor: "CPU".to_string(),
        recommended: true,
    };

    #[cfg(feature = "ffmpeg-sim")]
    {
        if !SIM_FFMPEG_INSTALLED.load(Ordering::Relaxed) {
            return SystemCapabilities {
                ffmpeg_available: false,
                ffprobe_available: false,
                ffmpeg_path: None,
                gpu_vendor: "CPU".to_string(),
                encoders: vec![cpu_fallback],
                recommended_codec: "libx265".to_string(),
            };
        }

        // Simulation installed state: build realistic encoder list directly from physical DXGI GPUs
        let mut working_indices: Vec<usize> = GPU_CANDIDATES
            .iter()
            .enumerate()
            .filter(|(_, cand)| vendor_rank.contains_key(cand.vendor))
            .map(|(i, _)| i)
            .collect();

        working_indices.sort_by_key(|&i| {
            let meta = &GPU_CANDIDATES[i];
            let (is_discrete, vram_mb) = vendor_rank.get(meta.vendor).copied().unwrap_or((false, 0));
            (
                !is_discrete,
                std::cmp::Reverse(vram_mb),
                meta.codec_priority,
                i,
            )
        });

        let mut encoders: Vec<DetectedEncoder> = working_indices
            .into_iter()
            .enumerate()
            .map(|(pos, idx)| {
                let meta = &GPU_CANDIDATES[idx];
                let (is_discrete, _) = vendor_rank.get(meta.vendor).copied().unwrap_or((false, 0));
                let base_label = if !is_discrete && vendor_rank.values().any(|(d, _)| *d) {
                    format!("{} (iGPU)", meta.label)
                } else {
                    meta.label.to_string()
                };
                DetectedEncoder {
                    id: meta.id.to_string(),
                    label: if pos == 0 {
                        format!("{} • Doporučeno", base_label)
                    } else {
                        base_label
                    },
                    vendor: meta.vendor.to_string(),
                    recommended: pos == 0,
                }
            })
            .collect();

        let (recommended_codec, gpu_vendor) = if let Some(first) = encoders.first() {
            (first.id.clone(), first.vendor.clone())
        } else {
            ("libx265".to_string(), "CPU".to_string())
        };

        let mut cpu_entry = cpu_fallback;
        cpu_entry.recommended = encoders.is_empty();
        if cpu_entry.recommended {
            cpu_entry.label = "CPU (x265) • Výchozí".to_string();
        }
        encoders.push(cpu_entry);

        let sim_path = local_ffmpeg_dir()
            .map(|d| d.join("bin").join("ffmpeg.exe").to_string_lossy().to_string())
            .unwrap_or_else(|| "C:\\Users\\Demo\\AppData\\Local\\SmartCompressor\\ffmpeg\\bin\\ffmpeg.exe".to_string());

        return SystemCapabilities {
            ffmpeg_available: true,
            ffprobe_available: true,
            ffmpeg_path: Some(format!("{} (Simulation)", sim_path)),
            gpu_vendor,
            encoders,
            recommended_codec,
        };
    }

    let ffmpeg_bin = resolve_binary("ffmpeg");
    let ffprobe_bin = resolve_binary("ffprobe");

    let Some(ffmpeg_path) = ffmpeg_bin else {
        return SystemCapabilities {
            ffmpeg_available: false,
            ffprobe_available: ffprobe_bin.is_some(),
            ffmpeg_path: None,
            gpu_vendor: "CPU".to_string(),
            encoders: vec![cpu_fallback],
            recommended_codec: "libx265".to_string(),
        };
    };

    let mut list_cmd = Command::new(&ffmpeg_path);
    list_cmd.kill_on_drop(true);
    #[cfg(target_os = "windows")]
    list_cmd.creation_flags(CREATE_NO_WINDOW);

    let list_text = match tokio::time::timeout(
        Duration::from_secs(5),
        list_cmd.args(["-hide_banner", "-encoders"]).output(),
    )
    .await
    {
        Ok(Ok(out)) => String::from_utf8_lossy(&out.stdout).to_string(),
        _ => String::new(),
    };

    let mut set = JoinSet::new();
    for (idx, cand) in GPU_CANDIDATES.iter().enumerate() {
        if list_text.contains(cand.id) {
            let bin = ffmpeg_path.clone();
            let id = cand.id;
            set.spawn(async move { (idx, probe_single_encoder(bin, id).await) });
        }
    }

    let mut working_indices: Vec<usize> = Vec::new();
    while let Some(joined) = set.join_next().await {
        if let Ok((idx, true)) = joined {
            working_indices.push(idx);
        }
    }

    // Sort working GPU encoders:
    // 1) Discrete GPU ALWAYS beats integrated GPU (e.g. NVIDIA GTX beats AMD Ryzen iGPU!)
    // 2) Higher dedicated VRAM vendor beats lower VRAM vendor
    // 3) Better codec generation (AV1 -> HEVC -> H.264)
    working_indices.sort_by_key(|&i| {
        let meta = &GPU_CANDIDATES[i];
        let (is_discrete, vram_mb) = vendor_rank.get(meta.vendor).copied().unwrap_or((false, 0));
        (
            !is_discrete,
            std::cmp::Reverse(vram_mb),
            meta.codec_priority,
            i,
        )
    });

    let mut encoders: Vec<DetectedEncoder> = working_indices
        .into_iter()
        .enumerate()
        .map(|(pos, idx)| {
            let meta = &GPU_CANDIDATES[idx];
            let (is_discrete, _) = vendor_rank.get(meta.vendor).copied().unwrap_or((false, 0));
            let base_label = if !is_discrete && vendor_rank.values().any(|(d, _)| *d) {
                format!("{} (iGPU)", meta.label)
            } else {
                meta.label.to_string()
            };
            DetectedEncoder {
                id: meta.id.to_string(),
                label: if pos == 0 {
                    format!("{} • Doporučeno", base_label)
                } else {
                    base_label
                },
                vendor: meta.vendor.to_string(),
                recommended: pos == 0,
            }
        })
        .collect();

    let (recommended_codec, gpu_vendor) = if let Some(first) = encoders.first() {
        (first.id.clone(), first.vendor.clone())
    } else {
        ("libx265".to_string(), "CPU".to_string())
    };

    encoders.push(DetectedEncoder {
        id: "libx265".to_string(),
        label: if encoders.is_empty() {
            "CPU (x265) • Výchozí".to_string()
        } else {
            "CPU (x265)".to_string()
        },
        vendor: "CPU".to_string(),
        recommended: encoders.is_empty(),
    });

    println!(
        "[SmartCompressor] System check: ffmpeg={} | gpu={} | recommended={} | encoders={}",
        ffmpeg_path.display(),
        gpu_vendor,
        recommended_codec,
        encoders.len()
    );

    SystemCapabilities {
        ffmpeg_available: true,
        ffprobe_available: ffprobe_bin.is_some(),
        ffmpeg_path: Some(ffmpeg_path.to_string_lossy().to_string()),
        gpu_vendor,
        encoders,
        recommended_codec,
    }
}

fn emit_install_progress(app: &AppHandle, percent: f64, stage: &str, detail: Option<String>) {
    let _ = app.emit("ffmpeg-install-status", stage);
    let _ = app.emit(
        "ffmpeg-install-progress",
        FfmpegInstallProgress {
            percent: percent.clamp(0.0, 100.0),
            stage: stage.to_string(),
            detail,
        },
    );
}

fn parse_curl_percent(line: &str) -> Option<f64> {
    // Handles both `curl -#` (`### 42.3%`) and default meter (` 42  91.2M  42 ...`)
    if let Some(pct_idx) = line.find('%') {
        let before = &line[..pct_idx];
        let token = before
            .split_whitespace()
            .last()
            .unwrap_or("")
            .replace(',', ".");
        if let Ok(v) = token.parse::<f64>() {
            if (0.0..=100.0).contains(&v) {
                return Some(v);
            }
        }
    }
    let first = line.split_whitespace().next()?;
    if first.chars().all(|c| c.is_ascii_digit()) {
        if let Ok(v) = first.parse::<f64>() {
            if (0.0..=100.0).contains(&v) {
                return Some(v);
            }
        }
    }
    None
}

/// Automatically downloads and extracts the official Windows FFmpeg Essentials build
/// into `%LOCALAPPDATA%\SmartCompressor\ffmpeg\bin` with live progress & detailed log events.
#[allow(unreachable_code)]
pub async fn install_ffmpeg_local(app: &AppHandle) -> Result<SystemCapabilities, String> {
    #[cfg(feature = "ffmpeg-sim")]
    {
        return simulate_install_ffmpeg(app).await;
    }

    let base_dir = local_ffmpeg_dir()
        .ok_or_else(|| "Nelze zjistit složku LOCALAPPDATA pro instalaci FFmpeg.".to_string())?;
    let bin_dir = base_dir.join("bin");
    let extract_dir = base_dir.join("_extract_tmp");
    let zip_path = base_dir.join("ffmpeg-essentials.zip");

    std::fs::create_dir_all(&base_dir)
        .map_err(|e| format!("Nelze vytvořit složku {}: {}", base_dir.display(), e))?;
    let _ = std::fs::remove_dir_all(&extract_dir);
    let _ = std::fs::remove_file(&zip_path);
    std::fs::create_dir_all(&extract_dir)
        .map_err(|e| format!("Nelze vytvořit dočasnou složku: {}", e))?;

    emit_install_progress(
        app,
        2.0,
        "download_start",
        Some(format!("URL: {}", FFMPEG_DOWNLOAD_URL)),
    );
    emit_install_progress(
        app,
        3.0,
        "download_start",
        Some(format!("Target: {}", bin_dir.display())),
    );

    let mut curl = Command::new("curl");
    curl.kill_on_drop(true);
    #[cfg(target_os = "windows")]
    curl.creation_flags(CREATE_NO_WINDOW);

    curl.args(["-L", "--fail", "--retry", "2", "--progress-bar", "-o"])
        .arg(&zip_path)
        .arg(FFMPEG_DOWNLOAD_URL)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    let mut child = curl
        .spawn()
        .map_err(|e| format!("Nelze spustit curl pro stažení FFmpeg: {}", e))?;

    if let Some(mut stderr) = child.stderr.take() {
        let mut buf = [0u8; 512];
        let mut pending = String::new();
        let mut last_reported_pct = -1i32;

        loop {
            match stderr.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => {
                    pending.push_str(&String::from_utf8_lossy(&buf[..n]));
                    while let Some(pos) = pending.find(['\r', '\n']) {
                        let line = pending[..pos].trim().to_string();
                        pending = pending[pos + 1..].to_string();
                        if line.is_empty() {
                            continue;
                        }
                        if let Some(dl_pct) = parse_curl_percent(&line) {
                            let rounded = dl_pct.round() as i32;
                            if rounded != last_reported_pct {
                                last_reported_pct = rounded;
                                let overall = 4.0 + dl_pct * 0.72; // 4% -> 76%
                                let detail = if rounded % 10 == 0 || rounded == 100 {
                                    Some(format!("Downloading FFmpeg archive: {}%", rounded))
                                } else {
                                    None
                                };
                                emit_install_progress(
                                    app,
                                    overall,
                                    &format!("download:{}", rounded),
                                    detail,
                                );
                            }
                        }
                    }
                }
                Err(_) => break,
            }
        }
    }

    let dl_status = child
        .wait()
        .await
        .map_err(|e| format!("Chyba stahování FFmpeg: {}", e))?;

    if !dl_status.success() {
        let _ = std::fs::remove_file(&zip_path);
        let _ = std::fs::remove_dir_all(&extract_dir);
        return Err(
            "Stažení FFmpeg selhalo. Zkontroluj připojení k internetu nebo nainstaluj FFmpeg ručně (winget install Gyan.FFmpeg)."
                .to_string(),
        );
    }

    let zip_mb = std::fs::metadata(&zip_path)
        .map(|m| m.len() as f64 / (1024.0 * 1024.0))
        .unwrap_or(0.0);
    emit_install_progress(
        app,
        78.0,
        "extracting",
        Some(format!(
            "Downloaded {:.1} MB. Extracting ffmpeg.exe & ffprobe.exe…",
            zip_mb
        )),
    );

    let mut tar = Command::new("tar");
    tar.kill_on_drop(true);
    #[cfg(target_os = "windows")]
    tar.creation_flags(CREATE_NO_WINDOW);

    let ex_status = tar
        .arg("-xf")
        .arg(&zip_path)
        .arg("-C")
        .arg(&extract_dir)
        .status()
        .await
        .map_err(|e| format!("Nelze rozbalit FFmpeg archiv (tar): {}", e))?;

    let _ = std::fs::remove_file(&zip_path);

    if !ex_status.success() {
        let _ = std::fs::remove_dir_all(&extract_dir);
        return Err("Rozbalení FFmpeg archivu selhalo.".to_string());
    }

    std::fs::create_dir_all(&bin_dir)
        .map_err(|e| format!("Nelze vytvořit složku {}: {}", bin_dir.display(), e))?;

    let ffmpeg_src = find_exe_recursive(&extract_dir, "ffmpeg.exe", 4)
        .ok_or_else(|| "Stažený archiv neobsahuje ffmpeg.exe.".to_string())?;
    let ffprobe_src = find_exe_recursive(&extract_dir, "ffprobe.exe", 4);

    let ffmpeg_dest = bin_dir.join("ffmpeg.exe");
    std::fs::copy(&ffmpeg_src, &ffmpeg_dest)
        .map_err(|e| format!("Chyba kopírování ffmpeg.exe: {}", e))?;
    emit_install_progress(
        app,
        88.0,
        "extracting",
        Some(format!("Installed: {}", ffmpeg_dest.display())),
    );

    if let Some(probe) = ffprobe_src {
        let probe_dest = bin_dir.join("ffprobe.exe");
        let _ = std::fs::copy(&probe, &probe_dest);
        emit_install_progress(
            app,
            92.0,
            "probing",
            Some(format!("Installed: {}", probe_dest.display())),
        );
    }

    let _ = std::fs::remove_dir_all(&extract_dir);

    emit_install_progress(
        app,
        95.0,
        "probing",
        Some("Testing hardware GPU encoders (AMD / NVIDIA / Intel)…".to_string()),
    );

    IGNORE_SYSTEM_FFMPEG.store(false, Ordering::Relaxed);
    let caps = detect_system_capabilities().await;
    emit_install_progress(
        app,
        100.0,
        "done",
        Some(format!(
            "Ready! Recommended: {} ({} encoders detected).",
            caps.recommended_codec,
            caps.encoders.len()
        )),
    );
    tokio::time::sleep(Duration::from_millis(550)).await;

    Ok(caps)
}

#[cfg(feature = "ffmpeg-sim")]
async fn simulate_install_ffmpeg(app: &AppHandle) -> Result<SystemCapabilities, String> {
    let bin_dir = local_ffmpeg_dir()
        .map(|d| d.join("bin"))
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Demo\AppData\Local\SmartCompressor\ffmpeg\bin"));

    emit_install_progress(
        app,
        2.0,
        "download_start",
        Some(format!("[SIM] URL: {}", FFMPEG_DOWNLOAD_URL)),
    );
    tokio::time::sleep(Duration::from_millis(280)).await;

    emit_install_progress(
        app,
        3.0,
        "download_start",
        Some(format!("[SIM] Target: {}", bin_dir.display())),
    );
    tokio::time::sleep(Duration::from_millis(420)).await;

    let total_mb = 91.4f64;
    for pct in 1..=100u32 {
        let overall = 4.0 + (pct as f64) * 0.72; // 4% -> 76%
        let detail = if pct % 10 == 0 || pct == 100 {
            let done_mb = total_mb * (pct as f64 / 100.0);
            Some(format!(
                "Downloading FFmpeg archive: {}% ({:.1} / {:.1} MB)",
                pct, done_mb, total_mb
            ))
        } else {
            None
        };
        emit_install_progress(app, overall, &format!("download:{}", pct), detail);

        // Slight natural jitter to mimic real HTTPS throughput (~18–26 MB/s)
        let delay_ms = match pct % 7 {
            0 => 65,
            3 => 55,
            _ => 38,
        };
        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
    }

    emit_install_progress(
        app,
        78.0,
        "extracting",
        Some(format!(
            "Downloaded {:.1} MB. Extracting ffmpeg.exe & ffprobe.exe…",
            total_mb
        )),
    );
    tokio::time::sleep(Duration::from_millis(900)).await;

    emit_install_progress(
        app,
        88.0,
        "extracting",
        Some(format!("Installed: {}", bin_dir.join("ffmpeg.exe").display())),
    );
    tokio::time::sleep(Duration::from_millis(550)).await;

    emit_install_progress(
        app,
        92.0,
        "probing",
        Some(format!("Installed: {}", bin_dir.join("ffprobe.exe").display())),
    );
    tokio::time::sleep(Duration::from_millis(450)).await;

    let gpus = enumerate_dxgi_gpus();
    for g in &gpus {
        emit_install_progress(
            app,
            94.0,
            "probing",
            Some(format!(
                "DXGI GPU: {} ({} MB VRAM, {})",
                g.name,
                g.dedicated_vram_mb,
                if g.is_discrete { "discrete" } else { "iGPU" }
            )),
        );
        tokio::time::sleep(Duration::from_millis(220)).await;
    }

    emit_install_progress(
        app,
        96.0,
        "probing",
        Some("Testing hardware GPU encoders (AMD / NVIDIA / Intel)…".to_string()),
    );
    tokio::time::sleep(Duration::from_millis(650)).await;

    SIM_FFMPEG_INSTALLED.store(true, Ordering::Relaxed);
    let caps = detect_system_capabilities().await;

    emit_install_progress(
        app,
        100.0,
        "done",
        Some(format!(
            "Ready! Recommended: {} ({} encoders detected).",
            caps.recommended_codec,
            caps.encoders.len()
        )),
    );
    tokio::time::sleep(Duration::from_millis(750)).await;

    Ok(caps)
}

/// Uninstalls SmartCompressor's managed local FFmpeg copy (and in simulation mode resets
/// the virtual FFmpeg state without touching any real files on disk).
#[allow(unreachable_code)]
pub async fn uninstall_ffmpeg_local() -> Result<SystemCapabilities, String> {
    #[cfg(feature = "ffmpeg-sim")]
    {
        SIM_FFMPEG_INSTALLED.store(false, Ordering::Relaxed);
        return Ok(detect_system_capabilities().await);
    }

    if let Some(base_dir) = local_ffmpeg_dir() {
        if base_dir.exists() {
            std::fs::remove_dir_all(&base_dir)
                .map_err(|e| format!("Nelze odstranit složku {}: {}", base_dir.display(), e))?;
        }
    }

    // Ignore system PATH FFmpeg for this session so the user gets the missing-FFmpeg
    // banner and can perform a clean 1-click reinstall right away.
    IGNORE_SYSTEM_FFMPEG.store(true, Ordering::Relaxed);
    Ok(detect_system_capabilities().await)
}

/// Returns free disk space (in bytes) on the volume containing `path` using Win32 `GetDiskFreeSpaceExW`.
#[cfg(target_os = "windows")]
pub fn get_free_disk_space(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    extern "system" {
        fn GetDiskFreeSpaceExW(
            lpDirectoryName: *const u16,
            lpFreeBytesAvailableToCaller: *mut u64,
            lpTotalNumberOfBytes: *mut u64,
            lpTotalNumberOfFreeBytes: *mut u64,
        ) -> i32;
    }

    let mut probe = path.to_path_buf();
    while !probe.exists() {
        if let Some(p) = probe.parent() {
            probe = p.to_path_buf();
        } else {
            break;
        }
    }

    let wide: Vec<u16> = probe
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut free_avail: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut total_free: u64 = 0;

    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_avail,
            &mut total_bytes,
            &mut total_free,
        )
    };

    if ok != 0 {
        Some(free_avail)
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
pub fn get_free_disk_space(_path: &Path) -> Option<u64> {
    None
}

/// Reveals the compressed output file or opens the output folder in Windows Explorer.
pub fn reveal_in_explorer(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        if !path.exists() {
            if let Some(parent) = path.parent() {
                if parent.exists() {
                    std::process::Command::new("explorer.exe")
                        .arg(parent)
                        .spawn()
                        .map_err(|e| format!("Nelze otevřít Průzkumník: {}", e))?;
                    return Ok(());
                }
            }
            return Err("Cesta na disku už neexistuje.".to_string());
        }
        let mut cmd = std::process::Command::new("explorer.exe");
        if path.is_dir() {
            cmd.arg(path);
        } else {
            let escaped = path.to_string_lossy().replace('"', "");
            cmd.raw_arg(format!("/select,\"{}\"", escaped));
        }
        cmd.spawn()
            .map_err(|e| format!("Nelze otevřít Průzkumník: {}", e))?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = path;
        Err("Nepodporovaná platforma".to_string())
    }
}

/// Opens a vetted GitHub release URL in the user's default browser.
pub fn open_github_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://github.com/chromczyt/") {
        return Err("Nepovolená URL adresa.".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        let mut cmd = std::process::Command::new("cmd");
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW)
            .args(["/C", "start", "", url])
            .spawn()
            .map_err(|e| format!("Nelze otevřít prohlížeč: {}", e))?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("Nepodporovaná platforma".to_string())
    }
}

#[derive(Serialize, Clone)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
}

fn parse_semver(v: &str) -> (u32, u32, u32) {
    let clean = v.trim().trim_start_matches(['v', 'V']);
    let mut parts = clean.split('.').map(|p| {
        p.chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u32>()
            .unwrap_or(0)
    });
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// Lightweight GitHub Releases update check (`chromczyt/SmartCompressor`).
pub async fn check_github_update() -> UpdateInfo {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let fallback = UpdateInfo {
        current_version: current.clone(),
        latest_version: current.clone(),
        update_available: false,
        release_url: "https://github.com/chromczyt/SmartCompressor/releases/latest".to_string(),
    };

    let mut curl = Command::new("curl");
    curl.kill_on_drop(true);
    #[cfg(target_os = "windows")]
    curl.creation_flags(CREATE_NO_WINDOW);

    let output = match tokio::time::timeout(
        Duration::from_secs(5),
        curl.args([
            "-sL",
            "--max-time",
            "4",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: SmartCompressor-App",
            "https://api.github.com/repos/chromczyt/SmartCompressor/releases/latest",
        ])
        .output(),
    )
    .await
    {
        Ok(Ok(out)) if out.status.success() => out,
        _ => return fallback,
    };

    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
        return fallback;
    };

    let Some(tag) = json.get("tag_name").and_then(|v| v.as_str()) else {
        return fallback;
    };

    let html_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .filter(|u| u.starts_with("https://github.com/chromczyt/"))
        .unwrap_or("https://github.com/chromczyt/SmartCompressor/releases/latest")
        .to_string();

    let latest_clean = tag.trim().trim_start_matches(['v', 'V']).to_string();
    let update_available = parse_semver(&latest_clean) > parse_semver(&current);

    UpdateInfo {
        current_version: current,
        latest_version: latest_clean,
        update_available,
        release_url: html_url,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dxgi_gpu_enumeration() {
        let gpus = enumerate_dxgi_gpus();
        for g in &gpus {
            println!("Detected DXGI GPU: {:?}", g);
        }
        assert!(!gpus.is_empty(), "Expected at least one GPU via DXGI");
    }
}
