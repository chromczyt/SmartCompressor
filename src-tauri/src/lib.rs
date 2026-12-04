mod compress;
mod system;
mod video;

use compress::{format_eta, ArchiveEntry, BatchProgress, TelemetryState};
use system::{SystemCapabilities, UpdateInfo};
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tokio::task::JoinSet;

const PRIORITY_COOLDOWN: Duration = Duration::from_millis(1200);

struct CancelState {
    cancelled: Arc<AtomicBool>,
    active_pids: Arc<Mutex<HashSet<u32>>>,
    bg_priority: Arc<AtomicBool>,
    last_priority_change: Mutex<Option<Instant>>,
}

impl CancelState {
    fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            active_pids: Arc::new(Mutex::new(HashSet::new())),
            bg_priority: Arc::new(AtomicBool::new(false)),
            last_priority_change: Mutex::new(None),
        }
    }

    fn apply_bg_priority_now(&self, enabled: bool) {
        self.bg_priority.store(enabled, Ordering::Relaxed);
        apply_current_process_priority(enabled);
        let pids: Vec<u32> = if let Ok(set) = self.active_pids.lock() {
            set.iter().copied().collect()
        } else {
            Vec::new()
        };
        for pid in pids {
            apply_pid_priority(pid, enabled);
        }
    }

    fn trigger_cancel_and_kill_all(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
        let pids: Vec<u32> = if let Ok(mut set) = self.active_pids.lock() {
            set.drain().collect()
        } else {
            Vec::new()
        };
        for pid in pids {
            println!("[SmartCompressor] Terminating child process PID {}", pid);
            kill_pid(pid);
        }
    }
}

#[cfg(target_os = "windows")]
pub fn apply_current_process_priority(below_normal: bool) {
    use std::os::windows::raw::HANDLE;
    const NORMAL_PRIORITY_CLASS: u32 = 0x00000020;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x00004000;
    extern "system" {
        fn GetCurrentProcess() -> HANDLE;
        fn SetPriorityClass(hProcess: HANDLE, dwPriorityClass: u32) -> i32;
    }
    let class = if below_normal {
        BELOW_NORMAL_PRIORITY_CLASS
    } else {
        NORMAL_PRIORITY_CLASS
    };
    unsafe {
        let _ = SetPriorityClass(GetCurrentProcess(), class);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_current_process_priority(_below_normal: bool) {}

#[cfg(target_os = "windows")]
pub fn apply_pid_priority(pid: u32, below_normal: bool) {
    use std::os::windows::raw::HANDLE;
    const PROCESS_SET_INFORMATION: u32 = 0x0200;
    const NORMAL_PRIORITY_CLASS: u32 = 0x00000020;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x00004000;
    extern "system" {
        fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> HANDLE;
        fn SetPriorityClass(hProcess: HANDLE, dwPriorityClass: u32) -> i32;
        fn CloseHandle(hObject: HANDLE) -> i32;
    }
    let class = if below_normal {
        BELOW_NORMAL_PRIORITY_CLASS
    } else {
        NORMAL_PRIORITY_CLASS
    };
    unsafe {
        let handle = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if !handle.is_null() {
            let _ = SetPriorityClass(handle, class);
            let _ = CloseHandle(handle);
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_pid_priority(_pid: u32, _below_normal: bool) {}

#[cfg(target_os = "windows")]
pub fn kill_pid(pid: u32) {
    use std::os::windows::raw::HANDLE;
    const PROCESS_TERMINATE: u32 = 0x0001;
    extern "system" {
        fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> HANDLE;
        fn TerminateProcess(hProcess: HANDLE, uExitCode: u32) -> i32;
        fn CloseHandle(hObject: HANDLE) -> i32;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if !handle.is_null() {
            let _ = TerminateProcess(handle, 1);
            let _ = CloseHandle(handle);
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn kill_pid(_pid: u32) {}

#[derive(Serialize)]
pub struct FileItem {
    pub path: String,
    pub size: u64,
    pub file_type: String,
    pub is_dir: bool,
}

fn default_gpu_concurrency() -> u32 {
    2
}

fn default_pack_videos_to_archive() -> bool {
    true
}

#[derive(Deserialize, Clone)]
pub struct Settings {
    pub video_quality: u32,
    pub video_codec: String,
    #[serde(default = "default_gpu_concurrency")]
    pub gpu_concurrency: u32,
    pub data_level: i32,
    pub threads: u32,
    pub bg_priority: bool,
    pub delete_original: bool,
    pub auto_cancel: bool,
    #[serde(default = "default_pack_videos_to_archive")]
    pub pack_videos_to_archive: bool,
    pub target_dir: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct ProgressPayload {
    pub percent: f64,
    pub eta: String,
    pub elapsed: String,
    pub speed_mbps: f64,
    pub peak_speed_mbps: f64,
    pub savings_percent: f64,
    pub saved_bytes: u64,
    pub processed_bytes: u64,
    pub total_bytes: u64,
    pub current_file: String,
}

#[derive(Clone, Serialize)]
pub struct CompressionSummary {
    pub orig_bytes: u64,
    pub final_bytes: u64,
    pub saved_bytes: u64,
    pub savings_percent: f64,
    pub elapsed: String,
    pub status_text: String,
    pub output_path: Option<String>,
    pub is_decompression: bool,
}

struct DirSummary {
    total_size: u64,
    video_size: u64,
    video_count: usize,
}

fn scan_dir_summary(path: &Path) -> DirSummary {
    let mut total_size = 0u64;
    let mut video_size = 0u64;
    let mut video_count = 0usize;

    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let entry_path = entry.path();
            if let Ok(meta) = entry.metadata() {
                if meta.is_dir() {
                    let sub = scan_dir_summary(&entry_path);
                    total_size = total_size.saturating_add(sub.total_size);
                    video_size = video_size.saturating_add(sub.video_size);
                    video_count += sub.video_count;
                } else {
                    let len = meta.len();
                    total_size = total_size.saturating_add(len);
                    if is_video_file(&entry_path) {
                        video_size = video_size.saturating_add(len);
                        video_count += 1;
                    }
                }
            }
        }
    }

    DirSummary {
        total_size,
        video_size,
        video_count,
    }
}

fn collect_folder_files(dir: &Path, videos: &mut Vec<PathBuf>, others: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        let mut sorted: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        sorted.sort();
        for path in sorted {
            if path.is_dir() {
                collect_folder_files(&path, videos, others);
            } else if is_video_file(&path) {
                videos.push(path);
            } else {
                others.push(path);
            }
        }
    }
}

fn is_video_folder(summary: &DirSummary) -> bool {
    summary.video_count > 0
        && summary.total_size > 0
        && (summary.video_size as f64 / summary.total_size as f64) >= 0.70
}

#[tauri::command]
async fn analyze_files(paths: Vec<String>) -> Result<Vec<FileItem>, String> {
    println!(
        "[SmartCompressor] analyze_files received {} path(s): {:?}",
        paths.len(),
        paths
    );

    tokio::task::spawn_blocking(move || {
        let mut items = Vec::new();
        for p in paths {
            let path = Path::new(&p);
            if !path.exists() {
                eprintln!("[SmartCompressor] Skipping non-existent path: {}", p);
                continue;
            }

            let meta = std::fs::metadata(path).map_err(|e| format!("{}: {}", p, e))?;
            let is_dir = meta.is_dir();

            let (size, file_type) = if is_dir {
                let summary = scan_dir_summary(path);
                if is_video_folder(&summary) {
                    (
                        summary.total_size,
                        format!("Složka videí ({}× GPU)", summary.video_count),
                    )
                } else {
                    (summary.total_size, "Složka".to_string())
                }
            } else {
                (meta.len(), identify_file(path))
            };

            items.push(FileItem {
                path: p,
                size,
                file_type,
                is_dir,
            });
        }
        Ok(items)
    })
    .await
    .map_err(|e| format!("Chyba analýzy souborů: {}", e))?
}

pub fn get_dir_size(path: &Path) -> u64 {
    let mut size = 0;
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_dir() {
                    size += get_dir_size(&entry.path());
                } else {
                    size += meta.len();
                }
            }
        }
    }
    size
}

fn is_video_file(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    matches!(
        ext.as_str(),
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "flv" | "wmv" | "m4v" | "ts" | "mts"
    )
}

fn identify_file(path: &Path) -> String {
    let lower_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    if lower_name.ends_with(".tar.zst") {
        return "Archiv k rozbalení (.tar.zst)".to_string();
    }
    if lower_name.ends_with(".zst") {
        return "Soubor k rozbalení (.zst)".to_string();
    }

    if is_video_file(path) {
        return "Video".to_string();
    }

    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "zip" | "7z" | "rar" | "jpg" | "jpeg" | "png" | "webp" | "gz" => {
            return "Již komprimovaný archiv".to_string()
        }
        _ => {}
    }

    if let Ok(Some(kind)) = infer::get_from_path(path) {
        let mime = kind.mime_type();
        if mime.starts_with("video/") {
            return "Video".to_string();
        }
        if mime.starts_with("image/") && (mime != "image/bmp" && mime != "image/tiff") {
            return "Již komprimovaný archiv".to_string();
        }
        if mime == "application/zip" || mime == "application/x-7z-compressed" {
            return "Již komprimovaný archiv".to_string();
        }
    }

    "Nekomprimovaná data".to_string()
}

struct VideoJob {
    worker_id: usize,
    source: PathBuf,
    target_override: Option<PathBuf>,
    display_label: Option<String>,
    bundle_idx: Option<usize>,
    archive_rel_if_compressed: Option<PathBuf>,
    archive_rel_if_original: Option<PathBuf>,
}

struct ArchiveBundlePlan {
    final_archive_path: PathBuf,
    staging_dir: PathBuf,
    original_sources_to_delete: Vec<PathBuf>,
    original_total_bytes: u64,
    entries: Vec<ArchiveEntry>,
}

enum DataJob {
    Folder { worker_id: usize, source: PathBuf },
    StoredFile { worker_id: usize, source: PathBuf },
    DataFile { worker_id: usize, source: PathBuf },
    DecompressTarZst { worker_id: usize, source: PathBuf },
    DecompressZst { worker_id: usize, source: PathBuf },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AdaptiveStage {
    Disabled,
    MeasuringAt2,
    MeasuringAt3,
    MeasuringAt4,
    Settled,
}

#[tauri::command]
async fn detect_system_capabilities() -> Result<SystemCapabilities, String> {
    Ok(system::detect_system_capabilities().await)
}

#[tauri::command]
async fn install_ffmpeg(app: AppHandle) -> Result<SystemCapabilities, String> {
    system::install_ffmpeg_local(&app).await
}

#[tauri::command]
async fn uninstall_ffmpeg() -> Result<SystemCapabilities, String> {
    system::uninstall_ffmpeg_local().await
}

#[tauri::command]
fn check_disk_space(target_path: String) -> Option<u64> {
    system::get_free_disk_space(Path::new(&target_path))
}

#[tauri::command]
fn reveal_in_explorer(path: String) -> Result<(), String> {
    system::reveal_in_explorer(Path::new(&path))
}

#[tauri::command]
async fn check_for_updates() -> UpdateInfo {
    system::check_github_update().await
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    system::open_github_url(&url)
}

#[tauri::command]
fn cancel_compression(cancel_state: State<'_, CancelState>) {
    cancel_state.trigger_cancel_and_kill_all();
}

#[tauri::command]
fn set_bg_priority(cancel_state: State<'_, CancelState>, enabled: bool) -> Result<bool, String> {
    let now = Instant::now();
    if let Ok(mut last) = cancel_state.last_priority_change.lock() {
        if let Some(prev) = *last {
            if now.duration_since(prev) < PRIORITY_COOLDOWN {
                return Err("Počkej chvilku před dalším přepnutím priority.".to_string());
            }
        }
        *last = Some(now);
    }

    cancel_state.apply_bg_priority_now(enabled);
    println!(
        "[SmartCompressor] Live priority switched -> {}",
        if enabled { "BELOW_NORMAL" } else { "NORMAL" }
    );
    Ok(enabled)
}

fn resolve_bundle_paths(
    bundle_name: &str,
    default_parent: &Path,
    settings: &Settings,
) -> (PathBuf, PathBuf) {
    let base_dir = if let Some(ref dir) = settings.target_dir {
        if !dir.is_empty() {
            PathBuf::from(dir)
        } else {
            default_parent.to_path_buf()
        }
    } else {
        default_parent.to_path_buf()
    };

    let final_archive = base_dir.join(format!("{}.tar.zst", bundle_name));
    let staging_dir = base_dir.join(format!("{}.__sc_staging", bundle_name));
    (final_archive, staging_dir)
}

#[tauri::command]
async fn start_compression(
    app: AppHandle,
    cancel_state: State<'_, CancelState>,
    files: Vec<String>,
    settings: Settings,
) -> Result<CompressionSummary, String> {
    let cancel_flag = Arc::clone(&cancel_state.cancelled);
    let active_pids = Arc::clone(&cancel_state.active_pids);
    let bg_priority = Arc::clone(&cancel_state.bg_priority);
    cancel_flag.store(false, Ordering::Relaxed);
    if let Ok(mut set) = active_pids.lock() {
        set.clear();
    }

    cancel_state.apply_bg_priority_now(settings.bg_priority);

    let settings_for_plan = settings.clone();
    let (mut video_jobs, data_jobs, mut bundles, total_batch_bytes): (
        VecDeque<VideoJob>,
        Vec<DataJob>,
        Vec<ArchiveBundlePlan>,
        u64,
    ) = tokio::task::spawn_blocking(move || {
        let mut v_jobs = VecDeque::new();
        let mut d_jobs = Vec::new();
        let mut bundle_plans: Vec<ArchiveBundlePlan> = Vec::new();
        let mut loose_videos_bundle_idx: Option<usize> = None;
        let mut total = 0u64;
        let mut next_id = 0usize;

        for file_path in files {
            let path = PathBuf::from(&file_path);
            if !path.exists() {
                continue;
            }

            if path.is_dir() {
                let summary = scan_dir_summary(&path);
                if is_video_folder(&summary) {
                    let mut vids = Vec::new();
                    let mut others = Vec::new();
                    collect_folder_files(&path, &mut vids, &mut others);

                    let folder_name = path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();

                    let bundle_idx = if settings_for_plan.pack_videos_to_archive {
                        let parent = path.parent().unwrap_or_else(|| Path::new("."));
                        let (final_archive_path, staging_dir) =
                            resolve_bundle_paths(&folder_name, parent, &settings_for_plan);

                        // Also include non-video sidecar files inside the folder so nothing is lost
                        let mut sidecar_entries = Vec::new();
                        let mut sidecar_bytes = 0u64;
                        for other in others {
                            let sz = std::fs::metadata(&other).map(|m| m.len()).unwrap_or(0);
                            sidecar_bytes = sidecar_bytes.saturating_add(sz);
                            let rel = other.strip_prefix(&path).unwrap_or(&other).to_path_buf();
                            sidecar_entries.push(ArchiveEntry {
                                disk_path: other,
                                rel_path: rel,
                            });
                        }

                        let idx = bundle_plans.len();
                        bundle_plans.push(ArchiveBundlePlan {
                            final_archive_path,
                            staging_dir,
                            original_sources_to_delete: vec![path.clone()],
                            original_total_bytes: sidecar_bytes,
                            entries: sidecar_entries,
                        });
                        Some(idx)
                    } else {
                        None
                    };

                    for v in vids {
                        let sz = std::fs::metadata(&v).map(|m| m.len()).unwrap_or(0);
                        total = total.saturating_add(sz);
                        let rel = v.strip_prefix(&path).unwrap_or(&v).to_path_buf();
                        let label = format!("{} / {}", folder_name, rel.display());

                        if let Some(b_idx) = bundle_idx {
                            bundle_plans[b_idx].original_total_bytes = bundle_plans[b_idx]
                                .original_total_bytes
                                .saturating_add(sz);
                            let stem = v.file_stem().unwrap_or_default().to_string_lossy();
                            let rel_parent = rel.parent().unwrap_or_else(|| Path::new(""));
                            let rel_mp4 = rel_parent.join(format!("{}.mp4", stem));
                            let staged_target = bundle_plans[b_idx].staging_dir.join(&rel_mp4);

                            v_jobs.push_back(VideoJob {
                                worker_id: next_id,
                                source: v,
                                target_override: Some(staged_target),
                                display_label: Some(label),
                                bundle_idx: Some(b_idx),
                                archive_rel_if_compressed: Some(rel_mp4),
                                archive_rel_if_original: Some(rel),
                            });
                        } else {
                            let target =
                                video::get_video_target_in_folder(&v, &path, &settings_for_plan);
                            v_jobs.push_back(VideoJob {
                                worker_id: next_id,
                                source: v,
                                target_override: Some(target),
                                display_label: Some(label),
                                bundle_idx: None,
                                archive_rel_if_compressed: None,
                                archive_rel_if_original: None,
                            });
                        }
                        next_id += 1;
                    }
                } else {
                    total = total.saturating_add(summary.total_size);
                    d_jobs.push(DataJob::Folder {
                        worker_id: next_id,
                        source: path,
                    });
                    next_id += 1;
                }
            } else {
                let sz = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                total = total.saturating_add(sz);
                match identify_file(&path).as_str() {
                    "Video" => {
                        if settings_for_plan.pack_videos_to_archive {
                            let b_idx = *loose_videos_bundle_idx.get_or_insert_with(|| {
                                let parent = path.parent().unwrap_or_else(|| Path::new("."));
                                let (final_archive_path, staging_dir) = resolve_bundle_paths(
                                    "SmartCompressor_videa",
                                    parent,
                                    &settings_for_plan,
                                );
                                let idx = bundle_plans.len();
                                bundle_plans.push(ArchiveBundlePlan {
                                    final_archive_path,
                                    staging_dir,
                                    original_sources_to_delete: Vec::new(),
                                    original_total_bytes: 0,
                                    entries: Vec::new(),
                                });
                                idx
                            });

                            bundle_plans[b_idx].original_sources_to_delete.push(path.clone());
                            bundle_plans[b_idx].original_total_bytes = bundle_plans[b_idx]
                                .original_total_bytes
                                .saturating_add(sz);

                            let stem = path.file_stem().unwrap_or_default().to_string_lossy();
                            let orig_name =
                                PathBuf::from(path.file_name().unwrap_or_default());
                            let rel_mp4 = PathBuf::from(format!("{}.mp4", stem));
                            let staged_target = bundle_plans[b_idx].staging_dir.join(&rel_mp4);

                            v_jobs.push_back(VideoJob {
                                worker_id: next_id,
                                source: path,
                                target_override: Some(staged_target),
                                display_label: None,
                                bundle_idx: Some(b_idx),
                                archive_rel_if_compressed: Some(rel_mp4),
                                archive_rel_if_original: Some(orig_name),
                            });
                        } else {
                            v_jobs.push_back(VideoJob {
                                worker_id: next_id,
                                source: path,
                                target_override: None,
                                display_label: None,
                                bundle_idx: None,
                                archive_rel_if_compressed: None,
                                archive_rel_if_original: None,
                            });
                        }
                        next_id += 1;
                    }
                    "Archiv k rozbalení (.tar.zst)" => {
                        d_jobs.push(DataJob::DecompressTarZst {
                            worker_id: next_id,
                            source: path,
                        });
                        next_id += 1;
                    }
                    "Soubor k rozbalení (.zst)" => {
                        d_jobs.push(DataJob::DecompressZst {
                            worker_id: next_id,
                            source: path,
                        });
                        next_id += 1;
                    }
                    "Již komprimovaný archiv" => {
                        d_jobs.push(DataJob::StoredFile {
                            worker_id: next_id,
                            source: path,
                        });
                        next_id += 1;
                    }
                    _ => {
                        d_jobs.push(DataJob::DataFile {
                            worker_id: next_id,
                            source: path,
                        });
                        next_id += 1;
                    }
                }
            }
        }

        (v_jobs, d_jobs, bundle_plans, total)
    })
    .await
    .map_err(|e| format!("Chyba přípravy fronty: {}", e))?;

    let total_items = video_jobs.len() + data_jobs.len();
    let telemetry = Arc::new(Mutex::new(TelemetryState::new(
        total_batch_bytes,
        total_items,
    )));
    let mut cancelled_count: usize = 0;
    let mut last_output_path: Option<PathBuf> = None;
    let mut any_decompression = false;
    let mut total_extracted_bytes: u64 = 0;
    let overall_start = std::time::Instant::now();

    // Helper to clean up staging directories on error or cancel
    let cleanup_staging = |plans: &[ArchiveBundlePlan]| {
        for b in plans {
            let _ = std::fs::remove_dir_all(&b.staging_dir);
        }
    };

    // 1. Run GPU/video jobs through the parallel (and optionally dynamically tuned) worker pool
    if !video_jobs.is_empty() {
        let is_gpu_codec = system::is_gpu_codec(&settings.video_codec);
        let dynamic_mode = is_gpu_codec && settings.gpu_concurrency == 0;
        let mut target_concurrency: usize = if !is_gpu_codec {
            1
        } else if dynamic_mode {
            2
        } else {
            settings.gpu_concurrency.clamp(1, 4) as usize
        };

        let mut adaptive_stage = if dynamic_mode && video_jobs.len() > 2 {
            AdaptiveStage::MeasuringAt2
        } else {
            AdaptiveStage::Disabled
        };
        let mut baseline_speed_2 = 0.0f64;
        let mut baseline_speed_3 = 0.0f64;

        struct VideoJobOutcome {
            source: PathBuf,
            bundle_idx: Option<usize>,
            archive_rel_if_compressed: Option<PathBuf>,
            archive_rel_if_original: Option<PathBuf>,
            res: compress::ItemCompressionResult,
        }

        let mut join_set: JoinSet<Result<VideoJobOutcome, String>> = JoinSet::new();
        let probe_interval = Duration::from_secs(12);
        let mut next_probe = tokio::time::Instant::now() + probe_interval;

        let handle_outcome = |outcome: VideoJobOutcome,
                              bundles: &mut [ArchiveBundlePlan],
                              cancelled_count: &mut usize,
                              last_output_path: &mut Option<PathBuf>| {
            if outcome.res.cancelled {
                *cancelled_count += 1;
            }
            if let Some(ref p) = outcome.res.output_path {
                if outcome.bundle_idx.is_none() {
                    *last_output_path = Some(p.clone());
                }
            }
            if let Some(b_idx) = outcome.bundle_idx {
                if let (Some(out_path), Some(rel_mp4)) = (
                    outcome.res.output_path,
                    outcome.archive_rel_if_compressed,
                ) {
                    bundles[b_idx].entries.push(ArchiveEntry {
                        disk_path: out_path,
                        rel_path: rel_mp4,
                    });
                } else if let Some(rel_orig) = outcome.archive_rel_if_original {
                    // Auto-cancelled (<5% savings): still include original video inside the archive!
                    bundles[b_idx].entries.push(ArchiveEntry {
                        disk_path: outcome.source,
                        rel_path: rel_orig,
                    });
                }
            }
        };

        while (!video_jobs.is_empty() && !cancel_flag.load(Ordering::Relaxed))
            || !join_set.is_empty()
        {
            while !cancel_flag.load(Ordering::Relaxed) && join_set.len() < target_concurrency {
                if let Some(job) = video_jobs.pop_front() {
                    let app_clone = app.clone();
                    let mut settings_clone = settings.clone();
                    // When packing into a final archive, never delete originals until the final .tar.zst succeeds!
                    if job.bundle_idx.is_some() {
                        settings_clone.delete_original = false;
                    }
                    let batch = BatchProgress {
                        worker_id: job.worker_id,
                        telemetry: Arc::clone(&telemetry),
                        cancel_flag: Arc::clone(&cancel_flag),
                        active_pids: Arc::clone(&active_pids),
                        bg_priority: Arc::clone(&bg_priority),
                    };
                    join_set.spawn(async move {
                        let res = video::compress_video(
                            &app_clone,
                            &job.source,
                            &settings_clone,
                            batch,
                            job.target_override,
                            job.display_label,
                        )
                        .await?;
                        Ok(VideoJobOutcome {
                            source: job.source,
                            bundle_idx: job.bundle_idx,
                            archive_rel_if_compressed: job.archive_rel_if_compressed,
                            archive_rel_if_original: job.archive_rel_if_original,
                            res,
                        })
                    });
                } else {
                    break;
                }
            }

            let probing_active = matches!(
                adaptive_stage,
                AdaptiveStage::MeasuringAt2
                    | AdaptiveStage::MeasuringAt3
                    | AdaptiveStage::MeasuringAt4
            ) && !video_jobs.is_empty()
                && !cancel_flag.load(Ordering::Relaxed);

            if probing_active {
                tokio::select! {
                    maybe_res = join_set.join_next() => {
                        if let Some(joined) = maybe_res {
                            match joined {
                                Ok(Ok(outcome)) => {
                                    handle_outcome(
                                        outcome,
                                        &mut bundles,
                                        &mut cancelled_count,
                                        &mut last_output_path,
                                    );
                                }
                                Ok(Err(err)) => {
                                    cancel_state.trigger_cancel_and_kill_all();
                                    while join_set.join_next().await.is_some() {}
                                    cleanup_staging(&bundles);
                                    return Err(err);
                                }
                                Err(e) => {
                                    cancel_state.trigger_cancel_and_kill_all();
                                    while join_set.join_next().await.is_some() {}
                                    cleanup_staging(&bundles);
                                    return Err(format!("Chyba GPU workeru: {}", e));
                                }
                            }
                        }
                    }
                    _ = tokio::time::sleep_until(next_probe) => {
                        let cur_speed = telemetry
                            .lock()
                            .map(|s| s.current_smoothed_mbps())
                            .unwrap_or(0.0);

                        match adaptive_stage {
                            AdaptiveStage::MeasuringAt2 => {
                                if cur_speed > 5.0 {
                                    baseline_speed_2 = cur_speed;
                                    target_concurrency = 3;
                                    adaptive_stage = AdaptiveStage::MeasuringAt3;
                                    println!(
                                        "[SmartCompressor] Dynamic GPU: 2x = {:.1} MB/s -> trying 3x",
                                        baseline_speed_2
                                    );
                                }
                                next_probe = tokio::time::Instant::now() + probe_interval;
                            }
                            AdaptiveStage::MeasuringAt3 => {
                                if cur_speed > baseline_speed_2 * 1.10 {
                                    baseline_speed_3 = cur_speed;
                                    target_concurrency = 4;
                                    adaptive_stage = AdaptiveStage::MeasuringAt4;
                                    println!(
                                        "[SmartCompressor] Dynamic GPU: 3x = {:.1} MB/s (> +10%) -> trying 4x",
                                        baseline_speed_3
                                    );
                                    next_probe = tokio::time::Instant::now() + probe_interval;
                                } else {
                                    target_concurrency = 2;
                                    adaptive_stage = AdaptiveStage::Settled;
                                    println!(
                                        "[SmartCompressor] Dynamic GPU: 3x = {:.1} MB/s vs 2x = {:.1} MB/s -> settling at 2x",
                                        cur_speed, baseline_speed_2
                                    );
                                }
                            }
                            AdaptiveStage::MeasuringAt4 => {
                                if cur_speed > baseline_speed_3 * 1.08 {
                                    target_concurrency = 4;
                                    println!(
                                        "[SmartCompressor] Dynamic GPU: 4x = {:.1} MB/s -> keeping 4x",
                                        cur_speed
                                    );
                                } else {
                                    target_concurrency = 3;
                                    println!(
                                        "[SmartCompressor] Dynamic GPU: 4x = {:.1} MB/s vs 3x = {:.1} MB/s -> settling at 3x",
                                        cur_speed, baseline_speed_3
                                    );
                                }
                                adaptive_stage = AdaptiveStage::Settled;
                            }
                            _ => {}
                        }
                    }
                }
            } else if let Some(joined) = join_set.join_next().await {
                match joined {
                    Ok(Ok(outcome)) => {
                        handle_outcome(
                            outcome,
                            &mut bundles,
                            &mut cancelled_count,
                            &mut last_output_path,
                        );
                    }
                    Ok(Err(err)) => {
                        cancel_state.trigger_cancel_and_kill_all();
                        while join_set.join_next().await.is_some() {}
                        cleanup_staging(&bundles);
                        return Err(err);
                    }
                    Err(e) => {
                        cancel_state.trigger_cancel_and_kill_all();
                        while join_set.join_next().await.is_some() {}
                        cleanup_staging(&bundles);
                        return Err(format!("Chyba GPU workeru: {}", e));
                    }
                }
            }
        }
    }

    if cancel_flag.load(Ordering::Relaxed) {
        cleanup_staging(&bundles);
        return Err("Komprese zrušena uživatelem".to_string());
    }

    // 2. Pack GPU-compressed videos into final `.tar.zst` archive(s) and remove temporary staging folders!
    let mut final_archived_orig_bytes = 0u64;
    let mut final_archived_new_bytes = 0u64;
    let packed_any_bundle = !bundles.is_empty();

    for bundle in &bundles {
        if cancel_flag.load(Ordering::Relaxed) {
            cleanup_staging(&bundles);
            return Err("Komprese zrušena uživatelem".to_string());
        }
        if bundle.entries.is_empty() {
            let _ = std::fs::remove_dir_all(&bundle.staging_dir);
            continue;
        }

        let entries: Vec<ArchiveEntry> = bundle
            .entries
            .iter()
            .map(|e| ArchiveEntry {
                disk_path: e.disk_path.clone(),
                rel_path: e.rel_path.clone(),
            })
            .collect();

        let pack_res = compress::pack_archive_bundle(
            &app,
            entries,
            bundle.final_archive_path.clone(),
            bundle.original_total_bytes,
            &settings,
            Arc::clone(&cancel_flag),
        )
        .await;

        match pack_res {
            Ok(archive_size) => {
                final_archived_orig_bytes =
                    final_archived_orig_bytes.saturating_add(bundle.original_total_bytes);
                final_archived_new_bytes = final_archived_new_bytes.saturating_add(archive_size);
                last_output_path = Some(bundle.final_archive_path.clone());
                // Clean up temporary individual compressed videos now that they are safely in `.tar.zst`
                let _ = std::fs::remove_dir_all(&bundle.staging_dir);
                // Only now delete originals if requested
                if settings.delete_original {
                    for src in &bundle.original_sources_to_delete {
                        if src.is_dir() {
                            let _ = std::fs::remove_dir_all(src);
                        } else {
                            let _ = std::fs::remove_file(src);
                        }
                    }
                }
            }
            Err(err) => {
                cleanup_staging(&bundles);
                return Err(err);
            }
        }
    }

    // 3. Run Zstd CPU data/folder jobs sequentially
    for job in data_jobs {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err("Komprese zrušena uživatelem".to_string());
        }

        match job {
            DataJob::Folder { worker_id, source } => {
                let batch = BatchProgress {
                    worker_id,
                    telemetry: Arc::clone(&telemetry),
                    cancel_flag: Arc::clone(&cancel_flag),
                    active_pids: Arc::clone(&active_pids),
                    bg_priority: Arc::clone(&bg_priority),
                };
                let res = compress::compress_folder(&app, &source, &settings, batch).await?;
                if res.cancelled {
                    cancelled_count += 1;
                }
                if let Some(p) = res.output_path {
                    last_output_path = Some(p);
                }
                let _ = res.orig_size;
            }
            DataJob::StoredFile { worker_id, source } => {
                let batch = BatchProgress {
                    worker_id,
                    telemetry: Arc::clone(&telemetry),
                    cancel_flag: Arc::clone(&cancel_flag),
                    active_pids: Arc::clone(&active_pids),
                    bg_priority: Arc::clone(&bg_priority),
                };
                let mut settings_mod = settings.clone();
                settings_mod.data_level = 0;
                let res = compress::compress_file(&app, &source, &settings_mod, batch).await?;
                if res.cancelled {
                    cancelled_count += 1;
                }
                if let Some(p) = res.output_path {
                    last_output_path = Some(p);
                }
                let _ = res.orig_size;
            }
            DataJob::DataFile { worker_id, source } => {
                let batch = BatchProgress {
                    worker_id,
                    telemetry: Arc::clone(&telemetry),
                    cancel_flag: Arc::clone(&cancel_flag),
                    active_pids: Arc::clone(&active_pids),
                    bg_priority: Arc::clone(&bg_priority),
                };
                let res = compress::compress_file(&app, &source, &settings, batch).await?;
                if res.cancelled {
                    cancelled_count += 1;
                }
                if let Some(p) = res.output_path {
                    last_output_path = Some(p);
                }
                let _ = res.orig_size;
            }
            DataJob::DecompressTarZst { worker_id, source } => {
                any_decompression = true;
                let batch = BatchProgress {
                    worker_id,
                    telemetry: Arc::clone(&telemetry),
                    cancel_flag: Arc::clone(&cancel_flag),
                    active_pids: Arc::clone(&active_pids),
                    bg_priority: Arc::clone(&bg_priority),
                };
                let (extracted_sz, out_dir) =
                    compress::decompress_tar_zst(&app, &source, &settings, batch).await?;
                total_extracted_bytes = total_extracted_bytes.saturating_add(extracted_sz);
                last_output_path = Some(out_dir);
            }
            DataJob::DecompressZst { worker_id, source } => {
                any_decompression = true;
                let batch = BatchProgress {
                    worker_id,
                    telemetry: Arc::clone(&telemetry),
                    cancel_flag: Arc::clone(&cancel_flag),
                    active_pids: Arc::clone(&active_pids),
                    bg_priority: Arc::clone(&bg_priority),
                };
                let (extracted_sz, out_file) =
                    compress::decompress_zst_file(&app, &source, &settings, batch).await?;
                total_extracted_bytes = total_extracted_bytes.saturating_add(extracted_sz);
                last_output_path = Some(out_file);
            }
        }
    }

    let output_path_str = last_output_path
        .as_ref()
        .map(|p| p.to_string_lossy().to_string());

    let mut summary = CompressionSummary {
        orig_bytes: total_batch_bytes,
        final_bytes: if any_decompression {
            total_extracted_bytes
        } else {
            total_batch_bytes
        },
        saved_bytes: 0,
        savings_percent: 0.0,
        elapsed: format_eta(overall_start.elapsed().as_secs_f64()),
        status_text: "Dokončeno".to_string(),
        output_path: output_path_str.clone(),
        is_decompression: any_decompression,
    };

    if let Ok(state) = telemetry.lock() {
        let total_elapsed = overall_start.elapsed().as_secs_f64().max(0.001);
        let (final_orig, final_new) = if any_decompression {
            (total_batch_bytes, total_extracted_bytes)
        } else if packed_any_bundle && final_archived_orig_bytes > 0 {
            (final_archived_orig_bytes, final_archived_new_bytes)
        } else {
            (state.completed_orig_bytes, state.completed_new_bytes)
        };

        let overall_speed_mbps = (final_orig as f64 / (1024.0 * 1024.0)) / total_elapsed;
        let overall_savings = if any_decompression {
            0.0
        } else if final_orig > 0 {
            100.0 - (final_new as f64 / final_orig as f64 * 100.0)
        } else {
            0.0
        };
        let saved_bytes = if any_decompression {
            0
        } else {
            final_orig.saturating_sub(final_new)
        };
        let elapsed_str = format_eta(total_elapsed);

        let final_status = if any_decompression {
            "Rozbalení dokončeno".to_string()
        } else if packed_any_bundle {
            if bundles.len() == 1 {
                format!(
                    "Dokončeno — zabaleno do {}",
                    bundles[0]
                        .final_archive_path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                )
            } else {
                format!("Dokončeno — vytvořeno {} archivů (.tar.zst)", bundles.len())
            }
        } else if cancelled_count > 0 {
            format!(
                "Dokončeno ({} položek přeskočeno kvůli úspoře < 5%)",
                cancelled_count
            )
        } else {
            "Dokončeno".to_string()
        };

        let _ = app.emit(
            "progress",
            ProgressPayload {
                percent: 100.0,
                eta: "0s".to_string(),
                elapsed: elapsed_str.clone(),
                speed_mbps: overall_speed_mbps,
                peak_speed_mbps: state.peak_speed_mbps().max(overall_speed_mbps),
                savings_percent: overall_savings,
                saved_bytes,
                processed_bytes: final_orig,
                total_bytes: total_batch_bytes.max(final_orig),
                current_file: final_status.clone(),
            },
        );

        summary = CompressionSummary {
            orig_bytes: final_orig,
            final_bytes: final_new,
            saved_bytes,
            savings_percent: overall_savings,
            elapsed: elapsed_str,
            status_text: final_status,
            output_path: output_path_str,
            is_decompression: any_decompression,
        };
    }

    Ok(summary)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(CancelState::new())
        .on_window_event(|window, event| {
            if matches!(
                event,
                WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed
            ) {
                if let Some(state) = window.app_handle().try_state::<CancelState>() {
                    state.trigger_cancel_and_kill_all();
                }
            }
        })
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            analyze_files,
            start_compression,
            cancel_compression,
            set_bg_priority,
            detect_system_capabilities,
            install_ffmpeg,
            uninstall_ffmpeg,
            check_disk_space,
            reveal_in_explorer,
            check_for_updates,
            open_external_url
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
