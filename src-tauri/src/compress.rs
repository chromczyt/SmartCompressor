use crate::{ProgressPayload, Settings};
use std::collections::{BTreeMap, VecDeque};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

const ROLLING_WINDOW: Duration = Duration::from_secs(10);

struct ActiveWorkerProgress {
    processed_input: u64,
    compressed_out: u64,
    label: String,
}

/// Shared smoothed telemetry state that persists across all items (and parallel GPU workers)
/// in a batch, giving a continuous 10-second rolling average for speed, ETA, and savings.
pub struct TelemetryState {
    pub batch_start: Instant,
    pub total_batch_bytes: u64,
    pub total_items: usize,
    pub completed_items: usize,
    pub completed_orig_bytes: u64,
    pub completed_new_bytes: u64,
    active_workers: BTreeMap<usize, ActiveWorkerProgress>,
    samples: VecDeque<(Instant, u64)>,
    last_update: Instant,
    last_emit: Instant,
    smoothed_mbps: f64,
    peak_speed_mbps: f64,
    smoothed_eta_secs: Option<f64>,
    smoothed_savings: Option<f64>,
}

impl TelemetryState {
    pub fn new(total_batch_bytes: u64, total_items: usize) -> Self {
        let now = Instant::now();
        let mut samples = VecDeque::with_capacity(64);
        samples.push_back((now, 0));
        Self {
            batch_start: now,
            total_batch_bytes: total_batch_bytes.max(1),
            total_items: total_items.max(1),
            completed_items: 0,
            completed_orig_bytes: 0,
            completed_new_bytes: 0,
            active_workers: BTreeMap::new(),
            samples,
            last_update: now,
            last_emit: now.checked_sub(Duration::from_millis(250)).unwrap_or(now),
            smoothed_mbps: 0.0,
            peak_speed_mbps: 0.0,
            smoothed_eta_secs: None,
            smoothed_savings: None,
        }
    }

    pub fn report_worker(
        &mut self,
        app: &AppHandle,
        worker_id: usize,
        processed_input: u64,
        compressed_out: u64,
        label: String,
        force_emit: bool,
    ) {
        self.active_workers.insert(
            worker_id,
            ActiveWorkerProgress {
                processed_input,
                compressed_out,
                label,
            },
        );

        let now = Instant::now();
        if !force_emit && now.duration_since(self.last_emit) < Duration::from_millis(200) {
            return;
        }
        self.emit_snapshot(app, now);
    }

    pub fn reset_worker(&mut self, worker_id: usize) {
        self.active_workers.remove(&worker_id);
    }

    pub fn finish_worker(
        &mut self,
        app: &AppHandle,
        worker_id: usize,
        orig_size: u64,
        effective_new_size: u64,
        status_override: Option<String>,
    ) {
        self.active_workers.remove(&worker_id);
        self.completed_items += 1;
        self.completed_orig_bytes = self.completed_orig_bytes.saturating_add(orig_size);
        self.completed_new_bytes = self.completed_new_bytes.saturating_add(effective_new_size);

        let now = Instant::now();
        if self.active_workers.is_empty() {
            let total_batch = self.total_batch_bytes.max(self.completed_orig_bytes).max(1);
            let percent =
                ((self.completed_orig_bytes as f64 / total_batch as f64) * 100.0).clamp(0.0, 100.0);
            let elapsed_secs = now.duration_since(self.batch_start).as_secs_f64().max(0.001);
            let avg_speed = (self.completed_orig_bytes as f64 / (1024.0 * 1024.0)) / elapsed_secs;
            let batch_savings = if self.completed_orig_bytes > 0 {
                100.0 - (self.completed_new_bytes as f64 / self.completed_orig_bytes as f64 * 100.0)
            } else {
                0.0
            };
            let saved_bytes = self
                .completed_orig_bytes
                .saturating_sub(self.completed_new_bytes);
            let done_all = self.completed_items >= self.total_items;

            let _ = app.emit(
                "progress",
                ProgressPayload {
                    percent,
                    eta: if done_all {
                        "0s".to_string()
                    } else {
                        "--:--".to_string()
                    },
                    elapsed: format_eta(elapsed_secs),
                    speed_mbps: if done_all {
                        avg_speed
                    } else {
                        self.smoothed_mbps.max(avg_speed)
                    },
                    peak_speed_mbps: self.peak_speed_mbps.max(avg_speed),
                    savings_percent: batch_savings,
                    saved_bytes,
                    processed_bytes: self.completed_orig_bytes,
                    total_bytes: total_batch,
                    current_file: status_override.unwrap_or_else(|| "Dokončeno".to_string()),
                },
            );
            self.last_emit = now;
        } else {
            self.emit_snapshot(app, now);
        }
    }

    pub fn current_smoothed_mbps(&self) -> f64 {
        self.smoothed_mbps
    }

    pub fn peak_speed_mbps(&self) -> f64 {
        self.peak_speed_mbps
    }

    fn emit_snapshot(&mut self, app: &AppHandle, now: Instant) {
        let active_in: u64 = self
            .active_workers
            .values()
            .map(|w| w.processed_input)
            .sum();
        let active_out: u64 = self
            .active_workers
            .values()
            .map(|w| w.compressed_out)
            .sum();

        let total_processed = self.completed_orig_bytes.saturating_add(active_in);
        let total_compressed = self.completed_new_bytes.saturating_add(active_out);
        let total_batch = self.total_batch_bytes.max(total_processed).max(1);

        let (speed_mbps, peak_speed_mbps, eta, elapsed, savings_percent, saved_bytes) =
            self.compute_smoothed(now, total_processed, total_batch, total_compressed);

        let percent = ((total_processed as f64 / total_batch as f64) * 100.0).clamp(0.0, 99.9);

        let current_file = if self.active_workers.len() > 1 {
            let names: Vec<&str> = self
                .active_workers
                .values()
                .map(|w| w.label.as_str())
                .collect();
            format!(
                "[{}× paralelně • {}/{} hotovo] {}",
                self.active_workers.len(),
                self.completed_items,
                self.total_items,
                names.join("  |  ")
            )
        } else if let Some(w) = self.active_workers.values().next() {
            if self.total_items > 1 {
                format!(
                    "[{}/{}] {}",
                    (self.completed_items + 1).min(self.total_items),
                    self.total_items,
                    w.label
                )
            } else {
                w.label.clone()
            }
        } else {
            "Zpracovávám…".to_string()
        };

        let _ = app.emit(
            "progress",
            ProgressPayload {
                percent,
                eta,
                elapsed,
                speed_mbps,
                peak_speed_mbps,
                savings_percent,
                saved_bytes,
                processed_bytes: total_processed,
                total_bytes: total_batch,
                current_file,
            },
        );

        self.last_emit = now;
    }

    fn compute_smoothed(
        &mut self,
        now: Instant,
        total_processed: u64,
        total_batch: u64,
        total_compressed: u64,
    ) -> (f64, f64, String, String, f64, u64) {
        let dt = now.duration_since(self.last_update).as_secs_f64().max(0.001);
        self.last_update = now;

        let last_sample_bytes = self.samples.back().map(|s| s.1).unwrap_or(0);
        let mono_processed = total_processed.max(last_sample_bytes);

        self.samples.push_back((now, mono_processed));
        while self.samples.len() > 2 {
            if let Some(&(oldest_time, _)) = self.samples.front() {
                if now.duration_since(oldest_time) > ROLLING_WINDOW {
                    self.samples.pop_front();
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        let rolling_mbps = if let Some(&(oldest_time, oldest_bytes)) = self.samples.front() {
            let win_secs = now.duration_since(oldest_time).as_secs_f64();
            if win_secs >= 0.15 {
                let delta_bytes = mono_processed.saturating_sub(oldest_bytes);
                (delta_bytes as f64 / (1024.0 * 1024.0)) / win_secs
            } else {
                self.smoothed_mbps
            }
        } else {
            0.0
        };

        if self.smoothed_mbps <= 0.01 && rolling_mbps > 0.0 {
            self.smoothed_mbps = rolling_mbps;
        } else {
            let alpha = (dt / 1.2).clamp(0.05, 0.25);
            self.smoothed_mbps = self.smoothed_mbps * (1.0 - alpha) + rolling_mbps * alpha;
        }

        if self.smoothed_mbps > self.peak_speed_mbps {
            self.peak_speed_mbps = self.smoothed_mbps;
        }

        let remaining_bytes = total_batch.saturating_sub(total_processed);
        let eta_str = if self.smoothed_mbps > 0.05 {
            let raw_eta_secs = (remaining_bytes as f64 / (1024.0 * 1024.0)) / self.smoothed_mbps;
            let eta_secs = match self.smoothed_eta_secs {
                None => raw_eta_secs,
                Some(prev) => {
                    let predicted = (prev - dt).max(0.0);
                    let eta_alpha = (dt / 2.0).clamp(0.04, 0.18);
                    predicted * (1.0 - eta_alpha) + raw_eta_secs * eta_alpha
                }
            };
            self.smoothed_eta_secs = Some(eta_secs);
            format_eta(eta_secs)
        } else {
            "--:--".to_string()
        };

        let elapsed_str = format_eta(now.duration_since(self.batch_start).as_secs_f64());

        let (savings_percent, saved_bytes) = if total_compressed > 0 && total_processed > 0 {
            let raw_savings =
                (100.0 - (total_compressed as f64 / total_processed as f64 * 100.0))
                    .clamp(-99.9, 99.9);
            let smooth = match self.smoothed_savings {
                None => raw_savings,
                Some(prev) => {
                    let s_alpha = (dt / 1.5).clamp(0.05, 0.2);
                    prev * (1.0 - s_alpha) + raw_savings * s_alpha
                }
            };
            self.smoothed_savings = Some(smooth);
            let est_saved = if smooth > 0.0 {
                ((total_processed as f64) * (smooth / 100.0)) as u64
            } else {
                0
            };
            (smooth, est_saved)
        } else {
            (-1.0, 0)
        };

        (
            self.smoothed_mbps.max(0.0),
            self.peak_speed_mbps.max(0.0),
            eta_str,
            elapsed_str,
            savings_percent,
            saved_bytes,
        )
    }
}

/// Context passed to each compression task (supports concurrent workers, instant kill, and live priority).
#[derive(Clone)]
pub struct BatchProgress {
    pub worker_id: usize,
    pub telemetry: Arc<Mutex<TelemetryState>>,
    pub cancel_flag: Arc<AtomicBool>,
    pub active_pids: Arc<Mutex<std::collections::HashSet<u32>>>,
    pub bg_priority: Arc<AtomicBool>,
}

/// Summary returned after compressing a single item (file, folder, or video).
pub struct ItemCompressionResult {
    pub orig_size: u64,
    pub output_path: Option<PathBuf>,
    pub cancelled: bool,
}

/// Wraps an underlying `Write` (e.g. output `File`) and counts compressed bytes written to disk.
pub struct CountingWriter<W: Write> {
    inner: W,
    bytes_written: Arc<AtomicU64>,
}

impl<W: Write> CountingWriter<W> {
    pub fn new(inner: W, bytes_written: Arc<AtomicU64>) -> Self {
        Self {
            inner,
            bytes_written,
        }
    }
}

impl<W: Write> Write for CountingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.bytes_written.fetch_add(n as u64, Ordering::Relaxed);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// Reports uncompressed bytes fed into a Zstd stream into `TelemetryState`.
pub struct ProgressTracker {
    app: AppHandle,
    batch: BatchProgress,
    item_total_bytes: u64,
    item_processed: u64,
    compressed_written: Arc<AtomicU64>,
    current_label: String,
    last_push: Instant,
}

impl ProgressTracker {
    pub fn new(
        app: AppHandle,
        batch: BatchProgress,
        item_total_bytes: u64,
        compressed_written: Arc<AtomicU64>,
        initial_label: String,
    ) -> Self {
        let now = Instant::now();
        Self {
            app,
            batch,
            item_total_bytes: item_total_bytes.max(1),
            item_processed: 0,
            compressed_written,
            current_label: initial_label,
            last_push: now.checked_sub(Duration::from_millis(250)).unwrap_or(now),
        }
    }

    pub fn set_label(&mut self, label: String) {
        self.current_label = label;
    }

    pub fn is_cancelled(&self) -> bool {
        self.batch.cancel_flag.load(Ordering::Relaxed)
    }

    pub fn add_bytes(&mut self, n: u64) {
        self.item_processed += n;
        let now = Instant::now();
        if now.duration_since(self.last_push) >= Duration::from_millis(180) {
            self.push(false);
            self.last_push = now;
        }
    }

    pub fn emit_status(&mut self, label: String) {
        self.current_label = label;
        self.push(true);
        self.last_push = Instant::now();
    }

    fn push(&self, force: bool) {
        let processed = self.item_processed.min(self.item_total_bytes);
        let comp = self.compressed_written.load(Ordering::Relaxed);
        if let Ok(mut state) = self.batch.telemetry.lock() {
            state.report_worker(
                &self.app,
                self.batch.worker_id,
                processed,
                comp,
                self.current_label.clone(),
                force,
            );
        }
    }
}

struct ProgressWriter<W: Write> {
    inner: W,
    tracker: ProgressTracker,
}

impl<W: Write> ProgressWriter<W> {
    fn new(inner: W, tracker: ProgressTracker) -> Self {
        Self { inner, tracker }
    }

    fn set_label(&mut self, label: String) {
        self.tracker.set_label(label);
    }

    fn into_parts(self) -> (W, ProgressTracker) {
        (self.inner, self.tracker)
    }
}

impl<W: Write> Write for ProgressWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.tracker.is_cancelled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "Komprese zrušena uživatelem",
            ));
        }
        let n = self.inner.write(buf)?;
        self.tracker.add_bytes(n as u64);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

pub fn format_eta(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return "--:--".to_string();
    }
    let total_secs = seconds.round() as u64;
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    if hours > 0 {
        format!("{}h {:02}m {:02}s", hours, mins, secs)
    } else if mins > 0 {
        format!("{}m {:02}s", mins, secs)
    } else {
        format!("{}s", secs)
    }
}

fn make_part_path(target: &Path) -> PathBuf {
    let mut os = target.as_os_str().to_os_string();
    os.push(".part");
    PathBuf::from(os)
}

fn append_dir_recursive<W: Write>(
    tar: &mut tar::Builder<ProgressWriter<W>>,
    root: &Path,
    current_dir: &Path,
    folder_display: &str,
    cancel_flag: &AtomicBool,
) -> Result<(), String> {
    let entries = std::fs::read_dir(current_dir)
        .map_err(|e| format!("Nelze číst složku {}: {}", current_dir.display(), e))?;

    for entry_res in entries {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err("Komprese zrušena uživatelem".to_string());
        }

        let entry = entry_res.map_err(|e| e.to_string())?;
        let path = entry.path();
        let rel_path = path
            .strip_prefix(root)
            .map_err(|e| e.to_string())?
            .to_path_buf();

        let file_type = entry.file_type().map_err(|e| e.to_string())?;

        if file_type.is_dir() {
            tar.append_dir(&rel_path, &path)
                .map_err(|e| format!("Chyba přidání složky {}: {}", path.display(), e))?;
            append_dir_recursive(tar, root, &path, folder_display, cancel_flag)?;
        } else {
            let file_label = format!("{} / {}", folder_display, rel_path.display());
            tar.get_mut().set_label(file_label);
            tar.append_path_with_name(&path, &rel_path)
                .map_err(|e| format!("Chyba balení {}: {}", path.display(), e))?;
        }
    }

    Ok(())
}

pub async fn compress_folder(
    app: &AppHandle,
    source: &Path,
    settings: &Settings,
    batch: BatchProgress,
) -> Result<ItemCompressionResult, String> {
    let app = app.clone();
    let source = source.to_path_buf();
    let settings = settings.clone();

    tokio::task::spawn_blocking(move || {
        let orig_size = crate::get_dir_size(&source);
        let final_target = get_target_path(&source, "tar.zst", &settings);
        let part_target = make_part_path(&final_target);
        let folder_name = source
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let run_result: Result<(), String> = (|| {
            let out_file = File::create(&part_target).map_err(|e| {
                format!(
                    "Nelze vytvořit výstupní soubor {}: {}",
                    part_target.display(),
                    e
                )
            })?;
            let compressed_written = Arc::new(AtomicU64::new(0));
            let counting_file = CountingWriter::new(out_file, Arc::clone(&compressed_written));

            let mut encoder = zstd::Encoder::new(counting_file, settings.data_level)
                .map_err(|e| e.to_string())?;
            encoder
                .multithread(settings.threads)
                .map_err(|e| e.to_string())?;

            let mut tracker = ProgressTracker::new(
                app.clone(),
                batch.clone(),
                orig_size,
                Arc::clone(&compressed_written),
                format!("Balení složky: {}", folder_name),
            );
            tracker.emit_status(format!("Balení složky: {}", folder_name));

            let progress_writer = ProgressWriter::new(encoder, tracker);
            let mut tar = tar::Builder::new(progress_writer);

            append_dir_recursive(
                &mut tar,
                &source,
                &source,
                &folder_name,
                &batch.cancel_flag,
            )?;

            let progress_writer = tar.into_inner().map_err(|e| e.to_string())?;
            let (encoder, mut tracker) = progress_writer.into_parts();

            tracker.emit_status(format!("Dokončuji a ukládám: {}.tar.zst…", folder_name));
            let mut counting = encoder.finish().map_err(|e| e.to_string())?;
            counting.flush().map_err(|e| e.to_string())?;
            drop(counting);
            Ok(())
        })();

        if let Err(err) = run_result {
            let _ = std::fs::remove_file(&part_target);
            return Err(err);
        }

        // Atomically rename .part -> final .tar.zst only after 100% completion & flush!
        let _ = std::fs::remove_file(&final_target);
        std::fs::rename(&part_target, &final_target).map_err(|e| {
            let _ = std::fs::remove_file(&part_target);
            format!("Nelze uložit finální archiv {}: {}", final_target.display(), e)
        })?;

        let new_size = std::fs::metadata(&final_target).map(|m| m.len()).unwrap_or(0);

        Ok(finalize_compression(
            &app,
            &source,
            &final_target,
            orig_size,
            new_size,
            &settings,
            &batch,
        ))
    })
    .await
    .map_err(|e| format!("Chyba vlákna komprese složky: {}", e))?
}

pub async fn compress_file(
    app: &AppHandle,
    source: &Path,
    settings: &Settings,
    batch: BatchProgress,
) -> Result<ItemCompressionResult, String> {
    let app = app.clone();
    let source = source.to_path_buf();
    let settings = settings.clone();

    tokio::task::spawn_blocking(move || {
        let final_target = get_target_path(&source, "zst", &settings);
        let part_target = make_part_path(&final_target);
        let file_name = source
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let orig_size = std::fs::metadata(&source).map(|m| m.len()).unwrap_or(0);

        let run_result: Result<(), String> = (|| {
            let mut in_file = File::open(&source)
                .map_err(|e| format!("Nelze otevřít soubor {}: {}", source.display(), e))?;
            let out_file = File::create(&part_target)
                .map_err(|e| format!("Nelze vytvořit soubor {}: {}", part_target.display(), e))?;

            let compressed_written = Arc::new(AtomicU64::new(0));
            let counting_file = CountingWriter::new(out_file, Arc::clone(&compressed_written));

            let mut encoder = zstd::Encoder::new(counting_file, settings.data_level)
                .map_err(|e| e.to_string())?;
            encoder
                .multithread(settings.threads)
                .map_err(|e| e.to_string())?;

            let mut tracker = ProgressTracker::new(
                app.clone(),
                batch.clone(),
                orig_size,
                Arc::clone(&compressed_written),
                file_name.clone(),
            );
            tracker.emit_status(file_name.clone());

            let mut buffer = vec![0u8; 1024 * 1024];
            loop {
                if batch.cancel_flag.load(Ordering::Relaxed) {
                    return Err("Komprese zrušena uživatelem".to_string());
                }
                let n = in_file.read(&mut buffer).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                encoder.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
                tracker.add_bytes(n as u64);
            }

            tracker.emit_status(format!("Dokončuji: {}.zst…", file_name));
            let mut counting = encoder.finish().map_err(|e| e.to_string())?;
            counting.flush().map_err(|e| e.to_string())?;
            drop(counting);
            Ok(())
        })();

        if let Err(err) = run_result {
            let _ = std::fs::remove_file(&part_target);
            return Err(err);
        }

        let _ = std::fs::remove_file(&final_target);
        std::fs::rename(&part_target, &final_target).map_err(|e| {
            let _ = std::fs::remove_file(&part_target);
            format!("Nelze uložit finální soubor {}: {}", final_target.display(), e)
        })?;

        let new_size = std::fs::metadata(&final_target).map(|m| m.len()).unwrap_or(0);

        Ok(finalize_compression(
            &app,
            &source,
            &final_target,
            orig_size,
            new_size,
            &settings,
            &batch,
        ))
    })
    .await
    .map_err(|e| format!("Chyba vlákna komprese souboru: {}", e))?
}

fn get_target_path(source: &Path, ext: &str, settings: &Settings) -> PathBuf {
    let mut target = if let Some(ref dir) = settings.target_dir {
        if !dir.is_empty() {
            PathBuf::from(dir).join(source.file_name().unwrap_or_default())
        } else {
            source.to_path_buf()
        }
    } else {
        source.to_path_buf()
    };

    let mut new_ext = target
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();
    if !new_ext.is_empty() {
        new_ext.push('.');
    }
    new_ext.push_str(ext);
    target.set_extension(new_ext);
    target
}

pub fn finalize_compression(
    app: &AppHandle,
    source: &Path,
    target: &Path,
    orig_size: u64,
    new_size: u64,
    settings: &Settings,
    batch: &BatchProgress,
) -> ItemCompressionResult {
    let savings = if orig_size > 0 {
        100.0 - (new_size as f64 / orig_size as f64 * 100.0)
    } else {
        0.0
    };

    let mut cancelled = false;
    let effective_new_size;

    if settings.auto_cancel && savings < 5.0 && settings.data_level > 0 {
        let _ = std::fs::remove_file(target);
        cancelled = true;
        effective_new_size = orig_size;
    } else {
        effective_new_size = new_size;
        if settings.delete_original {
            if source.is_dir() {
                let _ = std::fs::remove_dir_all(source);
            } else {
                let _ = std::fs::remove_file(source);
            }
        }
    }

    let name = source
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let status_text = if cancelled {
        Some(format!("Přeskočeno (úspora {:.1}% < 5%): {}", savings, name))
    } else {
        Some(format!("Dokončeno: {}", name))
    };

    if let Ok(mut state) = batch.telemetry.lock() {
        state.finish_worker(
            app,
            batch.worker_id,
            orig_size,
            effective_new_size,
            status_text,
        );
    }

    ItemCompressionResult {
        orig_size,
        output_path: if cancelled {
            None
        } else {
            Some(target.to_path_buf())
        },
        cancelled,
    }
}

/// Entry to include in a final `.tar.zst` bundle archive: (source path on disk, relative path inside tar).
pub struct ArchiveEntry {
    pub disk_path: PathBuf,
    pub rel_path: PathBuf,
}

/// Packs a list of files (e.g. GPU-compressed videos + any sidecar files) into a single
/// atomic `.tar.zst` archive, emitting live progress and cleaning up `.part` on error/cancel.
pub async fn pack_archive_bundle(
    app: &AppHandle,
    entries: Vec<ArchiveEntry>,
    final_archive: PathBuf,
    original_total_bytes: u64,
    settings: &Settings,
    cancel_flag: Arc<AtomicBool>,
) -> Result<u64, String> {
    let app = app.clone();
    let settings = settings.clone();

    tokio::task::spawn_blocking(move || {
        if let Some(parent) = final_archive.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                format!("Nelze vytvořit složku pro archiv {}: {}", parent.display(), e)
            })?;
        }

        let part_target = make_part_path(&final_archive);
        let archive_name = final_archive
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let total_input_bytes: u64 = entries
            .iter()
            .map(|e| std::fs::metadata(&e.disk_path).map(|m| m.len()).unwrap_or(0))
            .sum::<u64>()
            .max(1);

        let pack_telemetry = Arc::new(Mutex::new(TelemetryState::new(
            total_input_bytes,
            entries.len().max(1),
        )));
        let pack_batch = BatchProgress {
            worker_id: 0,
            telemetry: Arc::clone(&pack_telemetry),
            cancel_flag: Arc::clone(&cancel_flag),
            active_pids: Arc::new(Mutex::new(std::collections::HashSet::new())),
            bg_priority: Arc::new(AtomicBool::new(false)),
        };

        let run_result: Result<(), String> = (|| {
            let out_file = File::create(&part_target).map_err(|e| {
                format!("Nelze vytvořit archiv {}: {}", part_target.display(), e)
            })?;
            let compressed_written = Arc::new(AtomicU64::new(0));
            let counting_file = CountingWriter::new(out_file, Arc::clone(&compressed_written));

            let mut encoder = zstd::Encoder::new(counting_file, settings.data_level)
                .map_err(|e| e.to_string())?;
            encoder
                .multithread(settings.threads)
                .map_err(|e| e.to_string())?;

            let mut tracker = ProgressTracker::new(
                app.clone(),
                pack_batch.clone(),
                total_input_bytes,
                Arc::clone(&compressed_written),
                format!("Finální balení do archivu: {}", archive_name),
            );
            tracker.emit_status(format!("Finální balení do archivu: {}", archive_name));

            let progress_writer = ProgressWriter::new(encoder, tracker);
            let mut tar = tar::Builder::new(progress_writer);

            for entry in &entries {
                if cancel_flag.load(Ordering::Relaxed) {
                    return Err("Komprese zrušena uživatelem".to_string());
                }
                if !entry.disk_path.exists() {
                    continue;
                }
                let label = format!(
                    "Balím do {}: {}",
                    archive_name,
                    entry.rel_path.display()
                );
                tar.get_mut().set_label(label);
                tar.append_path_with_name(&entry.disk_path, &entry.rel_path)
                    .map_err(|e| {
                        format!(
                            "Chyba balení {} do archivu: {}",
                            entry.disk_path.display(),
                            e
                        )
                    })?;
            }

            let progress_writer = tar.into_inner().map_err(|e| e.to_string())?;
            let (encoder, mut tracker) = progress_writer.into_parts();

            tracker.emit_status(format!("Dokončuji a ukládám: {}…", archive_name));
            let mut counting = encoder.finish().map_err(|e| e.to_string())?;
            counting.flush().map_err(|e| e.to_string())?;
            drop(counting);
            Ok(())
        })();

        if let Err(err) = run_result {
            let _ = std::fs::remove_file(&part_target);
            return Err(err);
        }

        let _ = std::fs::remove_file(&final_archive);
        std::fs::rename(&part_target, &final_archive).map_err(|e| {
            let _ = std::fs::remove_file(&part_target);
            format!(
                "Nelze uložit finální archiv {}: {}",
                final_archive.display(),
                e
            )
        })?;

        let final_size = std::fs::metadata(&final_archive)
            .map(|m| m.len())
            .unwrap_or(0);

        let total_savings = if original_total_bytes > 0 {
            100.0 - (final_size as f64 / original_total_bytes as f64 * 100.0)
        } else {
            0.0
        };
        let saved_bytes = original_total_bytes.saturating_sub(final_size);

        if let Ok(state) = pack_telemetry.lock() {
            let elapsed_secs = state.batch_start.elapsed().as_secs_f64().max(0.001);
            let pack_speed = (total_input_bytes as f64 / (1024.0 * 1024.0)) / elapsed_secs;
            let _ = app.emit(
                "progress",
                ProgressPayload {
                    percent: 100.0,
                    eta: "0s".to_string(),
                    elapsed: format_eta(elapsed_secs),
                    speed_mbps: pack_speed,
                    peak_speed_mbps: state.peak_speed_mbps().max(pack_speed),
                    savings_percent: total_savings,
                    saved_bytes,
                    processed_bytes: original_total_bytes,
                    total_bytes: original_total_bytes,
                    current_file: format!("Archiv dokončen: {}", archive_name),
                },
            );
        }

        Ok(final_size)
    })
    .await
    .map_err(|e| format!("Chyba vlákna finálního balení: {}", e))?
}

/// Wraps a `Read` stream (input `.zst`/`.tar.zst` file) to report compressed bytes read
/// and enforce live cancellation cleanly.
struct ProgressReader<R: Read> {
    inner: R,
    app: AppHandle,
    batch: BatchProgress,
    total_input_bytes: u64,
    read_so_far: u64,
    extracted_out: Arc<AtomicU64>,
    current_label: String,
    last_push: Instant,
}

impl<R: Read> ProgressReader<R> {
    fn new(
        inner: R,
        app: AppHandle,
        batch: BatchProgress,
        total_input_bytes: u64,
        extracted_out: Arc<AtomicU64>,
        initial_label: String,
    ) -> Self {
        let now = Instant::now();
        Self {
            inner,
            app,
            batch,
            total_input_bytes: total_input_bytes.max(1),
            read_so_far: 0,
            extracted_out,
            current_label: initial_label,
            last_push: now.checked_sub(Duration::from_millis(250)).unwrap_or(now),
        }
    }

    fn emit_now(&mut self, force: bool) {
        let now = Instant::now();
        if !force && now.duration_since(self.last_push) < Duration::from_millis(180) {
            return;
        }
        let clamped = self.read_so_far.min(self.total_input_bytes);
        if let Ok(mut state) = self.batch.telemetry.lock() {
            state.report_worker(
                &self.app,
                self.batch.worker_id,
                clamped,
                0, // Decompression has no "space savings", keep savings neutral
                self.current_label.clone(),
                force,
            );
        }
        self.last_push = now;
    }
}

impl<R: Read> Read for ProgressReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.batch.cancel_flag.load(Ordering::Relaxed) {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "Komprese zrušena uživatelem",
            ));
        }
        let n = self.inner.read(buf)?;
        self.read_so_far = self.read_so_far.saturating_add(n as u64);
        self.emit_now(false);
        let _ = self.extracted_out.load(Ordering::Relaxed);
        Ok(n)
    }
}

/// Validates a tar relative entry path to prevent Zip-Slip / path-traversal attacks.
fn sanitize_tar_rel_path(rel: &Path) -> Option<PathBuf> {
    use std::path::Component;
    let mut clean = PathBuf::new();
    for comp in rel.components() {
        match comp {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if clean.as_os_str().is_empty() {
        None
    } else {
        Some(clean)
    }
}

/// Decompresses a `.tar.zst` archive into a folder, emitting live progress and checking path safety.
pub async fn decompress_tar_zst(
    app: &AppHandle,
    source: &Path,
    settings: &Settings,
    batch: BatchProgress,
) -> Result<(u64, PathBuf), String> {
    let app = app.clone();
    let source = source.to_path_buf();
    let settings = settings.clone();

    tokio::task::spawn_blocking(move || {
        let orig_size = std::fs::metadata(&source).map(|m| m.len()).unwrap_or(1);
        let file_name = source
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let folder_stem = file_name
            .strip_suffix(".tar.zst")
            .or_else(|| file_name.strip_suffix(".TAR.ZST"))
            .unwrap_or(&file_name);

        let base_dir = if let Some(ref dir) = settings.target_dir {
            if !dir.is_empty() {
                PathBuf::from(dir)
            } else {
                source.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
            }
        } else {
            source.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
        };

        let out_dir = base_dir.join(folder_stem);
        std::fs::create_dir_all(&out_dir)
            .map_err(|e| format!("Nelze vytvořit složku {}: {}", out_dir.display(), e))?;

        let in_file = File::open(&source)
            .map_err(|e| format!("Nelze otevřít archiv {}: {}", source.display(), e))?;
        let extracted_bytes = Arc::new(AtomicU64::new(0));
        let mut prog_reader = ProgressReader::new(
            in_file,
            app.clone(),
            batch.clone(),
            orig_size,
            Arc::clone(&extracted_bytes),
            format!("Rozbaluji: {}", file_name),
        );
        prog_reader.emit_now(true);

        let decoder = zstd::Decoder::new(prog_reader).map_err(|e| e.to_string())?;
        let mut archive = tar::Archive::new(decoder);

        let entries = archive.entries().map_err(|e| format!("Neplatný .tar.zst archiv: {}", e))?;
        for entry_res in entries {
            if batch.cancel_flag.load(Ordering::Relaxed) {
                return Err("Komprese zrušena uživatelem".to_string());
            }
            let mut entry = entry_res.map_err(|e| format!("Chyba čtení archivu: {}", e))?;
            let raw_path = entry
                .path()
                .map_err(|e| format!("Chyba cesty v archivu: {}", e))?
                .into_owned();

            let Some(safe_rel) = sanitize_tar_rel_path(&raw_path) else {
                continue;
            };
            let dest = out_dir.join(&safe_rel);
            let entry_type = entry.header().entry_type();

            if entry_type.is_dir() {
                std::fs::create_dir_all(&dest)
                    .map_err(|e| format!("Nelze vytvořit podsložku {}: {}", dest.display(), e))?;
            } else if entry_type.is_file() {
                if let Some(parent) = dest.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("Nelze vytvořit složku {}: {}", parent.display(), e))?;
                }
                let mut out_file = File::create(&dest)
                    .map_err(|e| format!("Nelze zapsat soubor {}: {}", dest.display(), e))?;
                let mut buf = vec![0u8; 1024 * 1024];
                loop {
                    if batch.cancel_flag.load(Ordering::Relaxed) {
                        drop(out_file);
                        let _ = std::fs::remove_file(&dest);
                        return Err("Komprese zrušena uživatelem".to_string());
                    }
                    let n = entry.read(&mut buf).map_err(|e| e.to_string())?;
                    if n == 0 {
                        break;
                    }
                    out_file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                    extracted_bytes.fetch_add(n as u64, Ordering::Relaxed);
                }
            }
        }

        let total_extracted = extracted_bytes.load(Ordering::Relaxed);
        if settings.delete_original {
            let _ = std::fs::remove_file(&source);
        }

        if let Ok(mut state) = batch.telemetry.lock() {
            state.finish_worker(
                &app,
                batch.worker_id,
                orig_size,
                orig_size,
                Some(format!("Rozbaleno do: {}", out_dir.display())),
            );
        }

        Ok((total_extracted, out_dir))
    })
    .await
    .map_err(|e| format!("Chyba vlákna rozbalování: {}", e))?
}

/// Decompresses a single `.zst` file atomically via `.part`, emitting live progress.
pub async fn decompress_zst_file(
    app: &AppHandle,
    source: &Path,
    settings: &Settings,
    batch: BatchProgress,
) -> Result<(u64, PathBuf), String> {
    let app = app.clone();
    let source = source.to_path_buf();
    let settings = settings.clone();

    tokio::task::spawn_blocking(move || {
        let orig_size = std::fs::metadata(&source).map(|m| m.len()).unwrap_or(1);
        let file_name = source
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let out_name = file_name
            .strip_suffix(".zst")
            .or_else(|| file_name.strip_suffix(".ZST"))
            .unwrap_or(&file_name);

        let base_dir = if let Some(ref dir) = settings.target_dir {
            if !dir.is_empty() {
                PathBuf::from(dir)
            } else {
                source.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
            }
        } else {
            source.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
        };

        std::fs::create_dir_all(&base_dir)
            .map_err(|e| format!("Nelze vytvořit složku {}: {}", base_dir.display(), e))?;

        let final_target = base_dir.join(out_name);
        let part_target = make_part_path(&final_target);
        let extracted_bytes = Arc::new(AtomicU64::new(0));

        let run_res: Result<(), String> = (|| {
            let in_file = File::open(&source)
                .map_err(|e| format!("Nelze otevřít soubor {}: {}", source.display(), e))?;
            let mut out_file = File::create(&part_target)
                .map_err(|e| format!("Nelze vytvořit soubor {}: {}", part_target.display(), e))?;

            let mut prog_reader = ProgressReader::new(
                in_file,
                app.clone(),
                batch.clone(),
                orig_size,
                Arc::clone(&extracted_bytes),
                format!("Rozbaluji: {}", file_name),
            );
            prog_reader.emit_now(true);

            let mut decoder = zstd::Decoder::new(prog_reader).map_err(|e| e.to_string())?;
            let mut buf = vec![0u8; 1024 * 1024];
            loop {
                if batch.cancel_flag.load(Ordering::Relaxed) {
                    return Err("Komprese zrušena uživatelem".to_string());
                }
                let n = decoder.read(&mut buf).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                out_file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                extracted_bytes.fetch_add(n as u64, Ordering::Relaxed);
            }
            out_file.flush().map_err(|e| e.to_string())?;
            Ok(())
        })();

        if let Err(err) = run_res {
            let _ = std::fs::remove_file(&part_target);
            return Err(err);
        }

        let _ = std::fs::remove_file(&final_target);
        std::fs::rename(&part_target, &final_target).map_err(|e| {
            let _ = std::fs::remove_file(&part_target);
            format!("Nelze uložit rozbalený soubor {}: {}", final_target.display(), e)
        })?;

        let total_extracted = extracted_bytes.load(Ordering::Relaxed);
        if settings.delete_original {
            let _ = std::fs::remove_file(&source);
        }

        if let Ok(mut state) = batch.telemetry.lock() {
            state.finish_worker(
                &app,
                batch.worker_id,
                orig_size,
                orig_size,
                Some(format!("Rozbaleno: {}", out_name)),
            );
        }

        Ok((total_extracted, final_target))
    })
    .await
    .map_err(|e| format!("Chyba vlákna rozbalování: {}", e))?
}
