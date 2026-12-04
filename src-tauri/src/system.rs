use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tokio::process::Command;
use tokio::task::JoinSet;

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

/// Resolves `ffmpeg` or `ffprobe` from either SmartCompressor's managed local folder
/// (`%LOCALAPPDATA%\SmartCompressor\ffmpeg\bin`) or the system `PATH`.
pub fn resolve_binary(name: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let file_name = if name.ends_with(".exe") {
        name.to_string()
    } else {
        format!("{}.exe", name)
    };
    #[cfg(not(target_os = "windows"))]
    let file_name = name.to_string();

    // 1. Check SmartCompressor's managed auto-installed folder first
    if let Some(base) = local_ffmpeg_dir() {
        let bin_candidate = base.join("bin").join(&file_name);
        if bin_candidate.is_file() {
            return Some(bin_candidate);
        }
        if let Some(found) = find_exe_recursive(&base, &file_name, 3) {
            return Some(found);
        }
    }

    // 2. Check executable directory (in case user dropped ffmpeg.exe next to SmartCompressor.exe)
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

    // 3. Scan system PATH cleanly in pure Rust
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
    priority: u8,
}

const GPU_CANDIDATES: &[CandidateMeta] = &[
    CandidateMeta {
        id: "av1_amf",
        label: "AV1 (AMD AMF GPU)",
        vendor: "AMD",
        priority: 1,
    },
    CandidateMeta {
        id: "av1_nvenc",
        label: "AV1 (NVIDIA NVENC GPU)",
        vendor: "NVIDIA",
        priority: 1,
    },
    CandidateMeta {
        id: "av1_qsv",
        label: "AV1 (Intel QSV GPU)",
        vendor: "Intel",
        priority: 1,
    },
    CandidateMeta {
        id: "hevc_amf",
        label: "HEVC (AMD AMF GPU)",
        vendor: "AMD",
        priority: 2,
    },
    CandidateMeta {
        id: "hevc_nvenc",
        label: "HEVC (NVIDIA NVENC GPU)",
        vendor: "NVIDIA",
        priority: 2,
    },
    CandidateMeta {
        id: "hevc_qsv",
        label: "HEVC (Intel QSV GPU)",
        vendor: "Intel",
        priority: 2,
    },
    CandidateMeta {
        id: "h264_amf",
        label: "H.264 (AMD AMF GPU)",
        vendor: "AMD",
        priority: 3,
    },
    CandidateMeta {
        id: "h264_nvenc",
        label: "H.264 (NVIDIA NVENC GPU)",
        vendor: "NVIDIA",
        priority: 3,
    },
    CandidateMeta {
        id: "h264_qsv",
        label: "H.264 (Intel QSV GPU)",
        vendor: "Intel",
        priority: 3,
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

pub async fn detect_system_capabilities() -> SystemCapabilities {
    let ffmpeg_bin = resolve_binary("ffmpeg");
    let ffprobe_bin = resolve_binary("ffprobe");

    let cpu_fallback = DetectedEncoder {
        id: "libx265".to_string(),
        label: "CPU (x265)".to_string(),
        vendor: "CPU".to_string(),
        recommended: true,
    };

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

    // 1. Check which encoders are compiled into this ffmpeg build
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

    // 2. Probe all compiled GPU encoders in parallel against actual hardware (~0.5s total)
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

    // Sort by priority (AV1 -> HEVC -> H.264), then stable order
    working_indices.sort_by_key(|&i| (GPU_CANDIDATES[i].priority, i));

    let mut encoders: Vec<DetectedEncoder> = working_indices
        .into_iter()
        .enumerate()
        .map(|(pos, idx)| {
            let meta = &GPU_CANDIDATES[idx];
            DetectedEncoder {
                id: meta.id.to_string(),
                label: if pos == 0 {
                    format!("{} • Doporučeno", meta.label)
                } else {
                    meta.label.to_string()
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

/// Automatically downloads and extracts the official Windows FFmpeg Essentials build
/// into `%LOCALAPPDATA%\SmartCompressor\ffmpeg\bin` without requiring admin privileges.
pub async fn install_ffmpeg_local(app: &AppHandle) -> Result<SystemCapabilities, String> {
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

    let _ = app.emit(
        "ffmpeg-install-status",
        "Stahuji FFmpeg Essentials (~90 MB z gyan.dev)…",
    );

    let mut curl = Command::new("curl");
    curl.kill_on_drop(true);
    #[cfg(target_os = "windows")]
    curl.creation_flags(CREATE_NO_WINDOW);

    let dl_status = curl
        .args(["-L", "--fail", "--retry", "2", "-o"])
        .arg(&zip_path)
        .arg(FFMPEG_DOWNLOAD_URL)
        .status()
        .await
        .map_err(|e| format!("Nelze spustit curl pro stažení FFmpeg: {}", e))?;

    if !dl_status.success() {
        let _ = std::fs::remove_file(&zip_path);
        let _ = std::fs::remove_dir_all(&extract_dir);
        return Err(
            "Stažení FFmpeg selhalo. Zkontroluj připojení k internetu nebo nainstaluj FFmpeg ručně (winget install Gyan.FFmpeg)."
                .to_string(),
        );
    }

    let _ = app.emit("ffmpeg-install-status", "Rozbaluji ffmpeg.exe a ffprobe.exe…");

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

    std::fs::copy(&ffmpeg_src, bin_dir.join("ffmpeg.exe"))
        .map_err(|e| format!("Chyba kopírování ffmpeg.exe: {}", e))?;
    if let Some(probe) = ffprobe_src {
        let _ = std::fs::copy(&probe, bin_dir.join("ffprobe.exe"));
    }

    let _ = std::fs::remove_dir_all(&extract_dir);

    let _ = app.emit(
        "ffmpeg-install-status",
        "FFmpeg nainstalován! Detekuji hardwarové kodéry GPU…",
    );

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

    // Walk up to an existing directory so GetDiskFreeSpaceExW succeeds even if target folder doesn't exist yet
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
            // Fall back to parent folder if exact file was moved/renamed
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
            // Use raw_arg so Windows explorer.exe receives `/select,"C:\path with spaces\file"` properly!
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
/// Fails silently / returns `update_available: false` when offline or before first release.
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
