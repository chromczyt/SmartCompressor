import "./style.css";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ask, open } from "@tauri-apps/plugin-dialog";
import {
  SUPPORTED_LANGUAGES,
  detectSystemLanguage,
  getActiveLanguage,
  getLangNativeName,
  getSavedLanguageSetting,
  setLanguageSetting,
  t,
  type LangCode,
  type Translations,
} from "./i18n";

interface FileItem {
  path: string;
  size: number;
  file_type: string;
  is_dir?: boolean;
}

type QueueStatus = "pending" | "active" | "done" | "error";

interface QueueItem extends FileItem {
  id: number;
  status: QueueStatus;
  savingsPercent?: number;
  savedBytes?: number;
  finalBytes?: number;
  elapsedText?: string;
  outputPath?: string | null;
  isDecompression?: boolean;
  errorMsg?: string;
}

interface UpdateInfo {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  release_url: string;
}

interface TauriDragDropPayload {
  paths?: string[];
  position?: { x: number; y: number };
}

interface DetectedEncoder {
  id: string;
  label: string;
  vendor: string;
  recommended: boolean;
}

interface SystemCapabilities {
  ffmpeg_available: boolean;
  ffprobe_available: boolean;
  ffmpeg_path: string | null;
  gpu_vendor: string;
  encoders: DetectedEncoder[];
  recommended_codec: string;
}

interface FfmpegInstallProgress {
  percent: number;
  stage: string;
  detail: string | null;
}

interface ProgressPayload {
  percent: number;
  eta: string;
  elapsed: string;
  speed_mbps: number;
  peak_speed_mbps: number;
  savings_percent: number;
  saved_bytes: number;
  processed_bytes: number;
  total_bytes: number;
  current_file: string;
}

interface CompressionSummary {
  orig_bytes: number;
  final_bytes: number;
  saved_bytes: number;
  savings_percent: number;
  elapsed: string;
  status_text: string;
  output_path: string | null;
  is_decompression: boolean;
}

interface ChartSample {
  t: number;
  speed: number;
  savings: number | null;
  savedBytes: number;
}

let queueItems: QueueItem[] = [];
let nextQueueId = 1;
let isCompressing = false;
let isInstallingFfmpeg = false;
let cancelRequested = false;
let bannerTimeout: number | null = null;
let lastCapabilities: SystemCapabilities | null = null;
let latestUpdateInfo: UpdateInfo | null = null;
const SETTINGS_STORAGE_KEY = "smartcompressor_settings_v1";

// DOM Elements
const dropZone = document.getElementById("drop-zone") as HTMLElement;
const browseFilesBtn = document.getElementById("browse-files-btn") as HTMLButtonElement;
const browseFoldersBtn = document.getElementById("browse-folders-btn") as HTMLButtonElement;
const browseTargetBtn = document.getElementById("browse-target-btn") as HTMLButtonElement;
const clearQueueBtn = document.getElementById("clear-queue-btn") as HTMLButtonElement;
const clearDoneBtn = document.getElementById("clear-done-btn") as HTMLButtonElement;
const fileList = document.getElementById("file-list") as HTMLElement;
const queueSummary = document.getElementById("queue-summary") as HTMLElement;
const hwStatusEl = document.getElementById("hw-status") as HTMLButtonElement;
const updatePill = document.getElementById("update-pill") as HTMLButtonElement;
const ffmpegBanner = document.getElementById("ffmpeg-banner") as HTMLElement;
const ffmpegBannerText = document.getElementById("ffmpeg-banner-text") as HTMLElement;
const installFfmpegBtn = document.getElementById("install-ffmpeg-btn") as HTMLButtonElement;
const ffmpegProgressArea = document.getElementById("ffmpeg-progress-area") as HTMLElement;
const ffmpegStageText = document.getElementById("ffmpeg-stage-text") as HTMLElement;
const ffmpegPercentText = document.getElementById("ffmpeg-percent-text") as HTMLElement;
const ffmpegProgressBar = document.getElementById("ffmpeg-progress-bar") as HTMLElement;
const ffmpegDetailsToggle = document.getElementById("ffmpeg-details-toggle") as HTMLButtonElement;
const ffmpegDetailsLabel = document.getElementById("ffmpeg-details-label") as HTMLElement;
const ffmpegDetailsLog = document.getElementById("ffmpeg-details-log") as HTMLElement;
const videoCodecSelect = document.getElementById("video-codec") as HTMLSelectElement;
const videoQualitySelect = document.getElementById("video-quality") as HTMLSelectElement;
const videoQualityTooltip = document.getElementById("video-quality-tooltip") as HTMLElement;
const gpuConcurrencySelect = document.getElementById("gpu-concurrency") as HTMLSelectElement;
const dataLevelSelect = document.getElementById("data-level") as HTMLSelectElement;
const packArchiveCheckbox = document.getElementById("pack-archive") as HTMLInputElement;
const autoCancelCheckbox = document.getElementById("auto-cancel") as HTMLInputElement;
const deleteOrigCheckbox = document.getElementById("delete-orig") as HTMLInputElement;
const langSelect = document.getElementById("lang-select") as HTMLSelectElement;
const queueCountBadge = document.getElementById("queue-count-badge") as HTMLElement;
const startBtn = document.getElementById("start-btn") as HTMLButtonElement;
const startBtnLabel = document.getElementById("start-btn-label") as HTMLElement;
const cancelBtn = document.getElementById("cancel-btn") as HTMLButtonElement;
const threadsSlider = document.getElementById("cpu-threads") as HTMLInputElement;
const threadsVal = document.getElementById("threads-val") as HTMLElement;
const bgPriorityCheckbox = document.getElementById("bg-priority") as HTMLInputElement;
const bgPriorityRow = bgPriorityCheckbox.closest(".toggle-row") as HTMLElement | null;
const targetDirInput = document.getElementById("target-dir") as HTMLInputElement;
const progressBar = document.getElementById("progress-bar") as HTMLElement;
const progressDot = document.getElementById("progress-dot") as HTMLElement;
const progressStateLabel = document.getElementById("progress-state-label") as HTMLElement;
const progText = document.getElementById("prog-text") as HTMLElement;
const etaEl = document.getElementById("eta") as HTMLElement;
const elapsedEl = document.getElementById("elapsed") as HTMLElement;
const processedDataEl = document.getElementById("processed-data") as HTMLElement;
const speedEl = document.getElementById("speed") as HTMLElement;
const peakSpeedEl = document.getElementById("peak-speed") as HTMLElement;
const savingsEl = document.getElementById("savings") as HTMLElement;
const savedBytesEl = document.getElementById("saved-bytes") as HTMLElement;
const chartWrap = document.getElementById("chart-wrap") as HTMLElement;
const unifiedCanvas = document.getElementById("unified-chart") as HTMLCanvasElement;
const chartTooltip = document.getElementById("chart-tooltip") as HTMLElement;
const currentFileEl = document.getElementById("current-file") as HTMLElement;
const statusBanner = document.getElementById("status-banner") as HTMLElement;

// 2027 Unified 2-Minute Smooth Steam Graph State
const CHART_WINDOW_MS = 120_000;
const CHART_SAMPLE_INTERVAL_MS = 500;
const MAX_CHART_POINTS = Math.floor(CHART_WINDOW_MS / CHART_SAMPLE_INTERVAL_MS);

let chartSamples: ChartSample[] = [];
let speedChartDisplayMax = 50;
let lastSamplePushMs = 0;
let hoverCanvasX: number | null = null;
let hoverCanvasY: number | null = null;

function formatBytes(bytes: number): string {
  if (bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const idx = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  const val = bytes / Math.pow(1024, idx);
  return `${val >= 100 || idx === 0 ? val.toFixed(0) : val.toFixed(2)} ${units[idx]}`;
}

function formatRelativeAge(ageSec: number): string {
  const tr = t();
  const s = Math.max(0, Math.round(ageSec));
  if (s <= 1) return tr.tooltipNow;
  const m = Math.floor(s / 60);
  const rem = s % 60;
  return m > 0 ? tr.tooltipAgoMin(m, String(rem).padStart(2, "0")) : tr.tooltipAgoSec(rem);
}

function translateFileType(raw: string): string {
  const tr = t();
  if (raw === "Video") return tr.badgeVideo;
  if (raw === "Složka") return tr.badgeFolder;
  if (raw === "Nekomprimovaná data") return tr.badgeUncompressed;
  if (raw === "Již komprimovaný archiv") return tr.badgeAlreadyCompressed;
  if (raw === "Archiv k rozbalení (.tar.zst)") return tr.badgeDecompressTar;
  if (raw === "Soubor k rozbalení (.zst)") return tr.badgeDecompressZst;
  const match = raw.match(/\((\d+)× GPU\)/);
  if (match) {
    return tr.badgeVideoFolder(match[1]);
  }
  return raw;
}

function translateEncoderLabel(enc: DetectedEncoder, isOnlyCpu: boolean): string {
  const tr = t();
  const base = enc.label
    .replace(/\s*•\s*Doporučeno$/i, "")
    .replace(/\s*•\s*Výchozí$/i, "");
  if (enc.recommended && !isOnlyCpu) {
    return `${base} • ${tr.recommendedTag}`;
  }
  if (enc.recommended && isOnlyCpu) {
    return `${base} • ${tr.defaultTag}`;
  }
  return base;
}

function populateLanguageDropdown() {
  const tr = t();
  const detectedCode = detectSystemLanguage();
  const detectedName = getLangNativeName(detectedCode);
  const currentSetting = getSavedLanguageSetting();

  langSelect.innerHTML = "";

  const autoOpt = document.createElement("option");
  autoOpt.value = "auto";
  autoOpt.textContent = tr.languageAuto(detectedName);
  if (currentSetting === "auto") autoOpt.selected = true;
  langSelect.appendChild(autoOpt);

  SUPPORTED_LANGUAGES.forEach((lang) => {
    const opt = document.createElement("option");
    opt.value = lang.code;
    opt.textContent = lang.nativeName;
    if (currentSetting === lang.code) opt.selected = true;
    langSelect.appendChild(opt);
  });
}

let lastRawStatusLine = "";
let lastFfmpegStage = "";

function translateBackendStatus(raw: string): string {
  const tr = t();
  let text = raw.trim();
  if (!text) return "";

  // Localize parallel header tag `[2× paralelně • 16/21 hotovo]`
  text = text.replace(
    /^\[(\d+)× paralelně • (\d+)\/(\d+) hotovo\]/,
    (_, workers, done, total) => `[${workers}× ${tr.parallelTag} • ${done}/${total} ${tr.doneShort}]`
  );

  if (text === "Dokončeno") return tr.stateDone;
  if (text === "Rozbalení dokončeno") return tr.statusExtractedDone;
  if (text === "Zpracovávám…") return `${tr.stateCompressing}…`;

  const packedMatch = text.match(/^Dokončeno — zabaleno do (.+)$/);
  if (packedMatch) return tr.statusPackedInto(packedMatch[1]);

  const multiArchMatch = text.match(/^Dokončeno — vytvořeno (\d+) archivů \(\.tar\.zst\)$/);
  if (multiArchMatch) return tr.statusCreatedArchives(multiArchMatch[1]);

  const skippedDoneMatch = text.match(/^Dokončeno \((\d+) položek přeskočeno kvůli úspoře < 5%\)$/);
  if (skippedDoneMatch) return tr.statusDoneWithSkipped(skippedDoneMatch[1]);

  if (text.startsWith("Dokončeno: ")) return `${tr.stateDone}: ${text.slice("Dokončeno: ".length)}`;
  if (text.startsWith("Rozbaleno do: ")) return `${tr.statusExtractedTo} ${text.slice("Rozbaleno do: ".length)}`;
  if (text.startsWith("Rozbaleno: ")) return `${tr.statusExtractedDone}: ${text.slice("Rozbaleno: ".length)}`;
  if (text.startsWith("Rozbaluji: ")) return `${tr.statusExtracting} ${text.slice("Rozbaluji: ".length)}`;
  if (text.startsWith("Balení složky: ")) return `${tr.statusPackingFolder} ${text.slice("Balení složky: ".length)}`;
  if (text.startsWith("Finální balení do archivu: ")) {
    return `${tr.statusFinalPacking} ${text.slice("Finální balení do archivu: ".length)}`;
  }

  const packIntoMatch = text.match(/^Balím do ([^:]+): (.+)$/);
  if (packIntoMatch) return tr.statusPackingInto(packIntoMatch[1], packIntoMatch[2]);

  if (text.startsWith("Dokončuji a ukládám: ")) {
    return `${tr.statusFinalizing} ${text.slice("Dokončuji a ukládám: ".length)}`;
  }
  if (text.startsWith("Dokončuji: ")) {
    return `${tr.statusFinalizing} ${text.slice("Dokončuji: ".length)}`;
  }
  if (text.startsWith("Archiv dokončen: ")) {
    return tr.statusPackedInto(text.slice("Archiv dokončen: ".length));
  }

  const skipItemMatch = text.match(/^Přeskočeno \(úspora ([^%]+)% < 5%\): (.+)$/);
  if (skipItemMatch) return tr.statusSkippedSmall(skipItemMatch[1], skipItemMatch[2]);

  return text;
}

function applyLanguageToDom() {
  const tr = t();
  document.documentElement.lang = getActiveLanguage();

  // Translate all static `data-i18n` elements cleanly
  document.querySelectorAll<HTMLElement>("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n") as keyof Translations | null;
    if (!key) return;
    const val = tr[key];
    if (typeof val === "string") {
      el.textContent = val;
    }
  });

  // Render simple beginner-friendly examples in Video Quality ⓘ tooltip
  videoQualityTooltip.innerHTML = `
    <span class="tip-line">${tr.qualityTipHigh}</span>
    <span class="tip-line">${tr.qualityTipBalanced}</span>
    <span class="tip-line">${tr.qualityTipCompact}</span>
  `;

  targetDirInput.placeholder = tr.targetDirPlaceholder;

  if (!isCompressing) {
    startBtnLabel.textContent = tr.startBtn;
    if (progressDot.classList.contains("done")) {
      progressStateLabel.textContent = tr.stateDone;
    } else {
      progressStateLabel.textContent = tr.stateReady;
    }
    if (lastRawStatusLine) {
      currentFileEl.textContent = translateBackendStatus(lastRawStatusLine);
    } else if (chartSamples.length === 0) {
      currentFileEl.textContent = tr.initialFileHint;
    }
  } else {
    startBtnLabel.textContent = cancelRequested ? tr.cancellingBtn : tr.compressingBtn;
    progressStateLabel.textContent = cancelRequested ? tr.stateCancelling : tr.stateCompressing;
    if (lastRawStatusLine) {
      currentFileEl.textContent = translateBackendStatus(lastRawStatusLine);
    }
  }

  if (lastCapabilities) {
    applySystemCapabilities(lastCapabilities);
  } else {
    hwStatusEl.textContent = tr.detectingGpu;
    if (videoCodecSelect.options.length === 1 && !lastCapabilities) {
      videoCodecSelect.options[0].textContent = tr.detectingEncoders;
    }
  }

  if (latestUpdateInfo?.update_available) {
    updatePill.textContent = tr.updateAvailablePill(latestUpdateInfo.latest_version);
    updatePill.classList.remove("hidden");
  }

  updateFfmpegDetailsToggleLabel();
  if (lastFfmpegStage) {
    ffmpegStageText.textContent = formatFfmpegStage(lastFfmpegStage);
  }

  populateLanguageDropdown();
  updateSliderFill();
  renderFileList();
  drawUnifiedChart();
}

langSelect.addEventListener("change", () => {
  const val = langSelect.value as "auto" | LangCode;
  setLanguageSetting(val);
  applyLanguageToDom();
});

function updateSliderFill() {
  const min = Number(threadsSlider.min) || 1;
  const max = Number(threadsSlider.max) || 32;
  const val = Number(threadsSlider.value) || 4;
  const pct = ((val - min) / (max - min)) * 100;
  threadsSlider.style.background = `linear-gradient(90deg, #6366f1 0%, #3b82f6 ${pct}%, #252b3b ${pct}%)`;
  threadsVal.textContent = t().threadsFormat(val);
}

function showBanner(message: string, kind: "info" | "success" | "error", durationMs = 4500) {
  if (bannerTimeout !== null) {
    window.clearTimeout(bannerTimeout);
    bannerTimeout = null;
  }
  statusBanner.textContent = message;
  statusBanner.className = `status-banner ${kind}`;
  if (durationMs > 0) {
    bannerTimeout = window.setTimeout(() => {
      statusBanner.classList.add("hidden");
    }, durationMs);
  }
}

// Unified 2-Minute Steam-Style Graph Renderer (Speed Bars+Curve + Savings Line + Interactive Hover)
function drawUnifiedChart() {
  const tr = t();
  const rect = unifiedCanvas.getBoundingClientRect();
  const width = Math.max(200, Math.floor(rect.width));
  const height = Math.max(90, Math.floor(rect.height));
  const dpr = window.devicePixelRatio || 1;

  if (
    unifiedCanvas.width !== Math.floor(width * dpr) ||
    unifiedCanvas.height !== Math.floor(height * dpr)
  ) {
    unifiedCanvas.width = Math.floor(width * dpr);
    unifiedCanvas.height = Math.floor(height * dpr);
  }

  const ctx = unifiedCanvas.getContext("2d");
  if (!ctx) return;

  ctx.save();
  ctx.scale(dpr, dpr);
  ctx.clearRect(0, 0, width, height);

  const padTop = 14;
  const padBottom = 18;
  const plotH = Math.max(20, height - padTop - padBottom);

  const rawMaxSpeed = chartSamples.reduce((m, s) => Math.max(m, s.speed), 12);
  const targetMax = Math.max(20, rawMaxSpeed * 1.18);
  speedChartDisplayMax =
    targetMax > speedChartDisplayMax
      ? speedChartDisplayMax * 0.78 + targetMax * 0.22
      : speedChartDisplayMax * 0.94 + targetMax * 0.06;
  const safeMaxSpeed = Math.max(10, speedChartDisplayMax);

  ctx.strokeStyle = "rgba(148, 163, 184, 0.08)";
  ctx.lineWidth = 1;
  ctx.setLineDash([3, 4]);
  for (const frac of [0.25, 0.5, 0.75, 1.0]) {
    const y = Math.round(padTop + plotH * (1 - frac)) + 0.5;
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(width, y);
    ctx.stroke();
  }
  ctx.setLineDash([]);

  ctx.fillStyle = "rgba(148, 163, 184, 0.42)";
  ctx.font = "600 9.5px 'Inter', 'Segoe UI', sans-serif";
  ctx.fillText("-2:00", 6, height - 5);
  ctx.fillText("-1:00", Math.round(width / 2) - 13, height - 5);
  ctx.textAlign = "right";
  ctx.fillText(tr.chartNow, width - 6, height - 5);
  ctx.textAlign = "left";

  ctx.fillStyle = "rgba(96, 165, 250, 0.65)";
  const speedScaleText = `${safeMaxSpeed >= 100 ? safeMaxSpeed.toFixed(0) : safeMaxSpeed.toFixed(1)} MB/s`;
  ctx.fillText(speedScaleText, 6, 11);

  ctx.fillStyle = "rgba(52, 211, 153, 0.62)";
  ctx.textAlign = "right";
  ctx.fillText("100%", width - 6, 11);
  ctx.textAlign = "left";

  if (chartSamples.length === 0) {
    ctx.fillStyle = "rgba(100, 116, 139, 0.5)";
    ctx.font = "500 12px 'Inter', 'Segoe UI', sans-serif";
    ctx.textAlign = "center";
    ctx.fillText(tr.chartEmptyHint, width / 2, padTop + plotH / 2 + 4);
    ctx.textAlign = "left";
    chartTooltip.classList.add("hidden");
    ctx.restore();
    return;
  }

  const slotCount = MAX_CHART_POINTS;
  const stepX = width / slotCount;
  const startSlot = slotCount - chartSamples.length;
  const barW = Math.max(1.6, stepX - 0.8);

  const speedPoints: Array<{ x: number; y: number }> = [];
  const savingsPoints: Array<{ x: number; y: number | null }> = [];

  const barGrad = ctx.createLinearGradient(0, padTop, 0, padTop + plotH);
  barGrad.addColorStop(0, "rgba(96, 165, 250, 0.42)");
  barGrad.addColorStop(1, "rgba(59, 130, 246, 0.08)");
  ctx.fillStyle = barGrad;

  for (let i = 0; i < chartSamples.length; i++) {
    const s = chartSamples[i];
    const xCenter = (startSlot + i + 0.5) * stepX;

    const speedNorm = Math.max(0, Math.min(1, s.speed / safeMaxSpeed));
    const speedY = padTop + plotH * (1 - speedNorm);
    const barH = Math.max(1, padTop + plotH - speedY);
    ctx.fillRect(xCenter - barW / 2, speedY, barW, barH);
    speedPoints.push({ x: xCenter, y: speedY });

    if (s.savings !== null) {
      const savNorm = Math.max(0, Math.min(1, s.savings / 100));
      savingsPoints.push({ x: xCenter, y: padTop + plotH * (1 - savNorm) });
    } else {
      savingsPoints.push({ x: xCenter, y: null });
    }
  }

  if (speedPoints.length >= 2) {
    const areaGrad = ctx.createLinearGradient(0, padTop, 0, padTop + plotH);
    areaGrad.addColorStop(0, "rgba(99, 102, 241, 0.24)");
    areaGrad.addColorStop(1, "rgba(59, 130, 246, 0.01)");

    ctx.beginPath();
    ctx.moveTo(speedPoints[0].x, padTop + plotH);
    ctx.lineTo(speedPoints[0].x, speedPoints[0].y);
    for (let i = 1; i < speedPoints.length; i++) {
      const prev = speedPoints[i - 1];
      const curr = speedPoints[i];
      ctx.quadraticCurveTo(prev.x, prev.y, (prev.x + curr.x) / 2, (prev.y + curr.y) / 2);
    }
    const lastSp = speedPoints[speedPoints.length - 1];
    ctx.lineTo(lastSp.x, lastSp.y);
    ctx.lineTo(lastSp.x, padTop + plotH);
    ctx.closePath();
    ctx.fillStyle = areaGrad;
    ctx.fill();

    ctx.beginPath();
    ctx.moveTo(speedPoints[0].x, speedPoints[0].y);
    for (let i = 1; i < speedPoints.length; i++) {
      const prev = speedPoints[i - 1];
      const curr = speedPoints[i];
      ctx.quadraticCurveTo(prev.x, prev.y, (prev.x + curr.x) / 2, (prev.y + curr.y) / 2);
    }
    ctx.lineTo(lastSp.x, lastSp.y);
    ctx.strokeStyle = "#60a5fa";
    ctx.lineWidth = 2;
    ctx.lineJoin = "round";
    ctx.lineCap = "round";
    ctx.stroke();
  }

  const validSavPts = savingsPoints.filter((p): p is { x: number; y: number } => p.y !== null);
  if (validSavPts.length >= 2) {
    ctx.beginPath();
    ctx.moveTo(validSavPts[0].x, validSavPts[0].y);
    for (let i = 1; i < validSavPts.length; i++) {
      const prev = validSavPts[i - 1];
      const curr = validSavPts[i];
      ctx.quadraticCurveTo(prev.x, prev.y, (prev.x + curr.x) / 2, (prev.y + curr.y) / 2);
    }
    const lastSav = validSavPts[validSavPts.length - 1];
    ctx.lineTo(lastSav.x, lastSav.y);
    ctx.strokeStyle = "#34d399";
    ctx.lineWidth = 2.1;
    ctx.lineJoin = "round";
    ctx.lineCap = "round";
    ctx.shadowColor = "rgba(52, 211, 153, 0.55)";
    ctx.shadowBlur = 6;
    ctx.stroke();
    ctx.shadowBlur = 0;
  }

  const headSp = speedPoints[speedPoints.length - 1];
  ctx.beginPath();
  ctx.arc(headSp.x, headSp.y, 3.2, 0, Math.PI * 2);
  ctx.fillStyle = "#ffffff";
  ctx.shadowColor = "rgba(96, 165, 250, 0.9)";
  ctx.shadowBlur = 9;
  ctx.fill();
  ctx.shadowBlur = 0;

  if (validSavPts.length > 0) {
    const headSav = validSavPts[validSavPts.length - 1];
    ctx.beginPath();
    ctx.arc(headSav.x, headSav.y, 3.2, 0, Math.PI * 2);
    ctx.fillStyle = "#a7f3d0";
    ctx.shadowColor = "rgba(52, 211, 153, 0.95)";
    ctx.shadowBlur = 9;
    ctx.fill();
    ctx.shadowBlur = 0;
  }

  if (hoverCanvasX !== null && hoverCanvasY !== null) {
    const hoveredSlot = Math.floor(hoverCanvasX / stepX);
    const idx = hoveredSlot - startSlot;
    if (idx >= 0 && idx < chartSamples.length) {
      const sample = chartSamples[idx];
      const spPt = speedPoints[idx];
      const savPt = savingsPoints[idx];

      ctx.strokeStyle = "rgba(226, 232, 240, 0.32)";
      ctx.lineWidth = 1;
      ctx.setLineDash([3, 3]);
      ctx.beginPath();
      ctx.moveTo(Math.round(spPt.x) + 0.5, padTop);
      ctx.lineTo(Math.round(spPt.x) + 0.5, padTop + plotH);
      ctx.stroke();
      ctx.setLineDash([]);

      ctx.beginPath();
      ctx.arc(spPt.x, spPt.y, 4.5, 0, Math.PI * 2);
      ctx.fillStyle = "#0f1117";
      ctx.fill();
      ctx.strokeStyle = "#60a5fa";
      ctx.lineWidth = 2.2;
      ctx.stroke();

      if (savPt.y !== null) {
        ctx.beginPath();
        ctx.arc(savPt.x, savPt.y, 4.5, 0, Math.PI * 2);
        ctx.fillStyle = "#0f1117";
        ctx.fill();
        ctx.strokeStyle = "#34d399";
        ctx.lineWidth = 2.2;
        ctx.stroke();
      }

      const newestT = chartSamples[chartSamples.length - 1].t;
      const ageSec = Math.max(0, (newestT - sample.t) / 1000);
      const savText =
        sample.savings !== null
          ? `${sample.savings.toFixed(1)}% (+${formatBytes(sample.savedBytes)})`
          : tr.calculating;

      chartTooltip.innerHTML = `
        <div class="tooltip-time">${formatRelativeAge(ageSec)}</div>
        <div class="tooltip-row"><span>${tr.tooltipSpeed}</span><strong class="blue">${sample.speed.toFixed(1)} MB/s</strong></div>
        <div class="tooltip-row"><span>${tr.tooltipSavings}</span><strong class="green">${savText}</strong></div>
      `;
      chartTooltip.classList.remove("hidden");

      const tipW = chartTooltip.offsetWidth || 160;
      const tipH = chartTooltip.offsetHeight || 64;
      const preferLeft = spPt.x + 14 + tipW > width - 6;
      const tipX = preferLeft ? Math.max(6, spPt.x - tipW - 14) : spPt.x + 14;
      const tipY = Math.max(6, Math.min(height - tipH - 6, hoverCanvasY - tipH / 2));
      chartTooltip.style.left = `${tipX}px`;
      chartTooltip.style.top = `${tipY}px`;
    } else {
      chartTooltip.classList.add("hidden");
    }
  } else {
    chartTooltip.classList.add("hidden");
  }

  ctx.restore();
}

chartWrap.addEventListener("mousemove", (e) => {
  const rect = unifiedCanvas.getBoundingClientRect();
  hoverCanvasX = e.clientX - rect.left;
  hoverCanvasY = e.clientY - rect.top;
  drawUnifiedChart();
});

chartWrap.addEventListener("mouseleave", () => {
  hoverCanvasX = null;
  hoverCanvasY = null;
  drawUnifiedChart();
});

// Initialize CPU thread slider
const logicalCores = Math.max(1, Math.min(64, navigator.hardwareConcurrency || 8));
threadsSlider.max = String(Math.max(16, logicalCores));
threadsSlider.value = String(Math.max(1, Math.floor(logicalCores / 2)));

// Persist settings automatically in localStorage (NEVER persisting delete_original = true for safety!)
interface PersistedSettings {
  video_codec?: string;
  video_quality?: string;
  gpu_concurrency?: string;
  data_level?: string;
  threads?: string;
  target_dir?: string;
  pack_videos_to_archive?: boolean;
  auto_cancel?: boolean;
  bg_priority?: boolean;
}

function saveSettingsToStorage() {
  const data: PersistedSettings = {
    video_codec: videoCodecSelect.value,
    video_quality: videoQualitySelect.value,
    gpu_concurrency: gpuConcurrencySelect.value,
    data_level: dataLevelSelect.value,
    threads: threadsSlider.value,
    target_dir: targetDirInput.value,
    pack_videos_to_archive: packArchiveCheckbox.checked,
    auto_cancel: autoCancelCheckbox.checked,
    bg_priority: bgPriorityCheckbox.checked,
  };
  try {
    window.localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(data));
  } catch {
    // Ignore storage quota errors
  }
}

let savedPreferredCodec: string | null = null;

function restoreSettingsFromStorage() {
  try {
    const raw = window.localStorage.getItem(SETTINGS_STORAGE_KEY);
    if (!raw) return;
    const data = JSON.parse(raw) as PersistedSettings;
    if (data.video_codec) savedPreferredCodec = data.video_codec;
    if (data.video_quality) videoQualitySelect.value = data.video_quality;
    if (data.gpu_concurrency) gpuConcurrencySelect.value = data.gpu_concurrency;
    if (data.data_level) dataLevelSelect.value = data.data_level;
    if (data.threads) {
      const clamped = Math.max(
        Number(threadsSlider.min) || 1,
        Math.min(Number(threadsSlider.max) || 32, parseInt(data.threads, 10) || 4)
      );
      threadsSlider.value = String(clamped);
    }
    if (typeof data.target_dir === "string") targetDirInput.value = data.target_dir;
    if (typeof data.pack_videos_to_archive === "boolean") {
      packArchiveCheckbox.checked = data.pack_videos_to_archive;
    }
    if (typeof data.auto_cancel === "boolean") autoCancelCheckbox.checked = data.auto_cancel;
    if (typeof data.bg_priority === "boolean") bgPriorityCheckbox.checked = data.bg_priority;
    // Always keep delete_original OFF on launch to protect users from accidental deletion
    deleteOrigCheckbox.checked = false;
  } catch {
    // Ignore malformed saved settings
  }
}

[
  videoCodecSelect,
  videoQualitySelect,
  gpuConcurrencySelect,
  dataLevelSelect,
  packArchiveCheckbox,
  autoCancelCheckbox,
].forEach((el) => el.addEventListener("change", saveSettingsToStorage));

targetDirInput.addEventListener("input", saveSettingsToStorage);

threadsSlider.addEventListener("input", () => {
  updateSliderFill();
  saveSettingsToStorage();
});

// Live background priority switching with 1.5s anti-spam cooldown
let priorityCooldownTimer: number | null = null;
bgPriorityCheckbox.addEventListener("change", async () => {
  const desired = bgPriorityCheckbox.checked;
  bgPriorityCheckbox.disabled = true;
  bgPriorityRow?.classList.add("cooldown");

  try {
    await invoke("set_bg_priority", { enabled: desired });
    saveSettingsToStorage();
    showBanner(desired ? t().priorityBgMsg : t().priorityNormalMsg, "info", 3000);
  } catch (err) {
    console.warn("[SmartCompressor] set_bg_priority:", err);
    bgPriorityCheckbox.checked = !desired;
    showBanner(`${err}`, "info", 2200);
  } finally {
    if (priorityCooldownTimer !== null) {
      window.clearTimeout(priorityCooldownTimer);
    }
    priorityCooldownTimer = window.setTimeout(() => {
      bgPriorityCheckbox.disabled = false;
      bgPriorityRow?.classList.remove("cooldown");
      priorityCooldownTimer = null;
    }, 1500);
  }
});

// Prevent default browser drag/drop navigation
window.addEventListener("dragover", (e) => e.preventDefault());
window.addEventListener("drop", (e) => e.preventDefault());

async function setupNativeDragDrop() {
  try {
    await listen<TauriDragDropPayload | string[]>("tauri://drag-enter", () => {
      dropZone.classList.add("dragover");
    });
    await listen<TauriDragDropPayload>("tauri://drag-over", () => {
      dropZone.classList.add("dragover");
    });
    await listen("tauri://drag-leave", () => {
      dropZone.classList.remove("dragover");
    });
    await listen<TauriDragDropPayload | string[]>("tauri://drag-drop", async (event) => {
      dropZone.classList.remove("dragover");
      const payload = event.payload;
      const paths = Array.isArray(payload)
        ? payload
        : Array.isArray(payload?.paths)
          ? payload.paths
          : [];
      if (paths.length > 0) {
        await addFiles(paths);
      }
    });
  } catch (err) {
    console.error("[SmartCompressor] Failed to register drag-and-drop listeners:", err);
  }
}

browseFilesBtn.addEventListener("click", async () => {
  try {
    const selected = await open({
      multiple: true,
      title: t().dialogFilesTitle,
    });
    if (!selected) return;
    const paths = Array.isArray(selected) ? selected : [selected];
    await addFiles(paths);
  } catch (err) {
    console.error("[SmartCompressor] File dialog error:", err);
    showBanner(t().dialogOpenFilesErr(String(err)), "error", 6000);
  }
});

browseFoldersBtn.addEventListener("click", async () => {
  try {
    const selected = await open({
      directory: true,
      multiple: true,
      title: t().dialogFoldersTitle,
    });
    if (!selected) return;
    const paths = Array.isArray(selected) ? selected : [selected];
    await addFiles(paths);
  } catch (err) {
    console.error("[SmartCompressor] Directory dialog error:", err);
    showBanner(t().dialogOpenFoldersErr(String(err)), "error", 6000);
  }
});

browseTargetBtn.addEventListener("click", async () => {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: t().dialogTargetTitle,
    });
    if (typeof selected === "string" && selected.length > 0) {
      targetDirInput.value = selected;
      saveSettingsToStorage();
    }
  } catch (err) {
    console.error("[SmartCompressor] Target dir dialog error:", err);
    showBanner(t().dialogOpenTargetErr(String(err)), "error", 6000);
  }
});

clearDoneBtn.addEventListener("click", () => {
  queueItems = queueItems.filter((item) => item.status !== "done");
  renderFileList();
});

clearQueueBtn.addEventListener("click", () => {
  if (isCompressing) {
    queueItems = queueItems.filter((item) => item.status === "active");
  } else {
    queueItems = [];
  }
  renderFileList();
});

async function addFiles(paths: string[]) {
  if (!paths.length) return;
  const tr = t();

  const activeOrPending = new Set(
    queueItems
      .filter((f) => f.status === "pending" || f.status === "active")
      .map((f) => f.path.toLowerCase())
  );
  const uniquePaths = paths.filter((p) => p && !activeOrPending.has(p.toLowerCase()));
  if (uniquePaths.length === 0) {
    showBanner(tr.alreadyInQueue, "info", 2800);
    return;
  }

  try {
    const items = await invoke<FileItem[]>("analyze_files", { paths: uniquePaths });
    if (items.length === 0) {
      showBanner(tr.noValidFiles, "error", 4000);
      return;
    }

    const newEntries: QueueItem[] = items.map((item) => ({
      ...item,
      id: nextQueueId++,
      status: "pending",
    }));

    queueItems = [...queueItems, ...newEntries];
    renderFileList();
    showBanner(
      isCompressing ? tr.addedToRunningQueue(items.length) : tr.addedToQueue(items.length),
      "info",
      3200
    );
  } catch (err) {
    console.error("[SmartCompressor] analyze_files error:", err);
    showBanner(tr.analyzeError(String(err)), "error", 6000);
  }
}

function getBadgeClass(fileType: string): string {
  if (fileType.includes("rozbalení")) return "badge-extract";
  if (fileType === "Video" || fileType.startsWith("Složka videí")) return "badge-video";
  if (fileType === "Složka") return "badge-dir";
  if (fileType === "Nekomprimovaná data") return "badge-data";
  return "badge-archive";
}

function getIconMarkup(file: QueueItem): { cls: string; svg: string } {
  if (file.status === "done") {
    return {
      cls: "file-icon is-done-icon",
      svg: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>`,
    };
  }
  if (file.file_type.includes("rozbalení")) {
    return {
      cls: "file-icon is-extract",
      svg: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z"/><path d="M12 12v10"/><path d="m16 16-4-4-4 4"/></svg>`,
    };
  }
  if (file.file_type === "Video" || file.file_type.startsWith("Složka videí")) {
    return {
      cls: "file-icon is-video",
      svg: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="14" x="3" y="5" rx="2"/><path d="m10 9 5 3-5 3Z"/></svg>`,
    };
  }
  if (file.is_dir || file.file_type === "Složka") {
    return {
      cls: "file-icon is-dir",
      svg: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>`,
    };
  }
  return {
    cls: file.file_type === "Nekomprimovaná data" ? "file-icon is-data" : "file-icon",
    svg: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/></svg>`,
  };
}

function getBaseName(fullPath: string): string {
  const cleaned = fullPath.replace(/[\\/]+$/, "");
  const parts = cleaned.split(/[\\/]/);
  return parts[parts.length - 1] || fullPath;
}

function createQueueRow(file: QueueItem): HTMLElement {
  const tr = t();
  const row = document.createElement("div");
  row.className = `file-item${
    file.status === "active"
      ? " is-active"
      : file.status === "done"
        ? " is-done"
        : file.status === "error"
          ? " is-error"
          : ""
  }`;

  const main = document.createElement("div");
  main.className = "file-main";

  const iconInfo = getIconMarkup(file);
  const iconEl = document.createElement("div");
  iconEl.className = iconInfo.cls;
  iconEl.innerHTML = iconInfo.svg;

  const meta = document.createElement("div");
  meta.className = "file-meta";

  const nameEl = document.createElement("span");
  nameEl.className = "file-name";
  nameEl.textContent = getBaseName(file.path);
  nameEl.title = file.path;

  const pathEl = document.createElement("span");
  pathEl.className = "file-path";
  pathEl.textContent =
    file.status === "error" && file.errorMsg ? file.errorMsg : file.path;
  pathEl.title = file.path;

  meta.append(nameEl, pathEl);
  main.append(iconEl, meta);

  const right = document.createElement("div");
  right.className = "file-right";

  const sizeEl = document.createElement("span");
  sizeEl.className = "file-size";
  sizeEl.textContent = formatBytes(file.size);

  const badgeEl = document.createElement("span");
  if (file.status === "active") {
    badgeEl.className = "type-badge badge-running";
    badgeEl.textContent = tr.badgeRunning;
  } else if (file.status === "done") {
    badgeEl.className = "type-badge badge-done";
    const dur = file.elapsedText || "0s";
    if (file.isDecompression) {
      badgeEl.textContent = tr.badgeExtracted(formatBytes(file.finalBytes || file.size), dur);
    } else {
      const sav =
        typeof file.savingsPercent === "number"
          ? `${file.savingsPercent >= 0 ? "−" : "+"}${Math.abs(file.savingsPercent).toFixed(1)}%`
          : "0%";
      badgeEl.textContent = tr.badgeDone(sav, dur);
      if (file.savedBytes && file.savedBytes > 0) {
        badgeEl.title = `${formatBytes(file.savedBytes)} (${dur})`;
      }
    }
  } else if (file.status === "error") {
    badgeEl.className = "type-badge badge-error";
    badgeEl.textContent = tr.badgeError;
  } else {
    badgeEl.className = `type-badge ${getBadgeClass(file.file_type)}`;
    badgeEl.textContent = translateFileType(file.file_type);
  }

  right.append(sizeEl, badgeEl);

  if (file.status === "done" && file.outputPath) {
    const outPath = file.outputPath;
    const revealBtn = document.createElement("button");
    revealBtn.type = "button";
    revealBtn.className = "reveal-btn";
    revealBtn.title = tr.openInExplorerTitle;
    revealBtn.setAttribute("aria-label", tr.openInExplorerTitle);
    revealBtn.innerHTML = `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>`;
    revealBtn.addEventListener("click", async () => {
      try {
        await invoke("reveal_in_explorer", { path: outPath });
      } catch (err) {
        showBanner(`${err}`, "error", 4000);
      }
    });
    right.append(revealBtn);
  }

  const removeBtn = document.createElement("button");
  removeBtn.type = "button";
  removeBtn.className = "remove-btn";
  removeBtn.title = tr.removeItemTitle;
  removeBtn.setAttribute("aria-label", `${tr.removeItemTitle}: ${getBaseName(file.path)}`);
  removeBtn.innerHTML = `<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>`;
  removeBtn.disabled = file.status === "active";
  removeBtn.addEventListener("click", () => {
    if (file.status === "active") return;
    queueItems = queueItems.filter((q) => q.id !== file.id);
    renderFileList();
  });

  right.append(removeBtn);
  row.append(main, right);
  return row;
}

function renderFileList() {
  const tr = t();
  const activeOrPending = queueItems.filter(
    (item) => item.status === "active" || item.status === "pending" || item.status === "error"
  );
  const doneItems = queueItems.filter((item) => item.status === "done");
  const pendingCount = queueItems.filter((item) => item.status === "pending").length;
  const activeCount = queueItems.filter((item) => item.status === "active").length;
  const remainingBytes = queueItems
    .filter((item) => item.status === "pending" || item.status === "active")
    .reduce((sum, item) => sum + item.size, 0);

  queueSummary.textContent = tr.queueSummary(pendingCount + activeCount, formatBytes(remainingBytes));
  queueCountBadge.textContent = String(queueItems.length);
  clearDoneBtn.classList.toggle("hidden", doneItems.length === 0);
  clearQueueBtn.classList.toggle("hidden", queueItems.length === 0);
  startBtn.disabled = pendingCount === 0 || isCompressing;

  fileList.innerHTML = "";

  if (queueItems.length === 0) {
    const empty = document.createElement("div");
    empty.className = "empty-queue";
    empty.innerHTML = `<span>${tr.emptyQueue}</span>`;
    fileList.appendChild(empty);
    return;
  }

  const orderedActive = [
    ...activeOrPending.filter((i) => i.status === "active"),
    ...activeOrPending.filter((i) => i.status === "pending"),
    ...activeOrPending.filter((i) => i.status === "error"),
  ];

  orderedActive.forEach((item) => fileList.appendChild(createQueueRow(item)));

  if (doneItems.length > 0) {
    const divider = document.createElement("div");
    divider.className = "queue-section-divider";
    divider.textContent = tr.doneSection(doneItems.length);
    fileList.appendChild(divider);

    doneItems.forEach((item) => fileList.appendChild(createQueueRow(item)));
  }
}

function pushChartSample(speedVal: number, savingsVal: number | null, savedBytes: number) {
  const now = Date.now();
  if (chartSamples.length === 0 || now - lastSamplePushMs >= CHART_SAMPLE_INTERVAL_MS) {
    chartSamples.push({
      t: now,
      speed: speedVal,
      savings: savingsVal,
      savedBytes,
    });
    lastSamplePushMs = now;
  } else {
    const latest = chartSamples[chartSamples.length - 1];
    latest.t = now;
    latest.speed = latest.speed * 0.5 + speedVal * 0.5;
    if (savingsVal !== null) {
      latest.savings = latest.savings !== null ? latest.savings * 0.5 + savingsVal * 0.5 : savingsVal;
    }
    latest.savedBytes = savedBytes;
  }

  const cutoff = now - CHART_WINDOW_MS;
  while (
    chartSamples.length > MAX_CHART_POINTS ||
    (chartSamples.length > 2 && chartSamples[0].t < cutoff)
  ) {
    chartSamples.shift();
  }
}

async function setupProgressListener() {
  try {
    await listen<ProgressPayload>("progress", (event) => {
      const payload = event.payload;
      const pct = Math.max(0, Math.min(100, payload.percent || 0));
      const speedVal = Math.max(0, payload.speed_mbps || 0);
      const peakVal = Math.max(speedVal, payload.peak_speed_mbps || 0);

      progressBar.style.width = `${pct}%`;
      progText.textContent = `${pct.toFixed(1)}%`;
      etaEl.textContent = payload.eta || "--:--";
      elapsedEl.textContent = payload.elapsed || "0s";
      processedDataEl.textContent = `${formatBytes(payload.processed_bytes || 0)} / ${formatBytes(payload.total_bytes || 0)}`;
      speedEl.textContent = `${speedVal.toFixed(1)} MB/s`;
      peakSpeedEl.textContent = `${peakVal.toFixed(1)} MB/s`;

      let savForChart: number | null = null;
      if (typeof payload.savings_percent === "number" && payload.savings_percent < 0) {
        savingsEl.textContent = t().calculating;
        savedBytesEl.textContent = "+0 B";
      } else {
        const savPct = payload.savings_percent || 0;
        savForChart = Math.max(0, Math.min(100, savPct));
        savingsEl.textContent = `${savPct.toFixed(1)}%`;
        savedBytesEl.textContent = `+${formatBytes(payload.saved_bytes || 0)}`;
      }

      pushChartSample(speedVal, savForChart, payload.saved_bytes || 0);
      lastRawStatusLine = payload.current_file || "";
      currentFileEl.textContent = translateBackendStatus(lastRawStatusLine);
      drawUnifiedChart();
    });
  } catch (err) {
    console.error("[SmartCompressor] Failed to register progress listener:", err);
  }
}

function readCurrentSettings() {
  return {
    video_quality: parseInt((document.getElementById("video-quality") as HTMLSelectElement).value, 10),
    video_codec: videoCodecSelect.value,
    gpu_concurrency: parseInt((document.getElementById("gpu-concurrency") as HTMLSelectElement).value, 10),
    data_level: parseInt((document.getElementById("data-level") as HTMLSelectElement).value, 10),
    threads: parseInt(threadsSlider.value, 10),
    bg_priority: bgPriorityCheckbox.checked,
    delete_original: (document.getElementById("delete-orig") as HTMLInputElement).checked,
    auto_cancel: (document.getElementById("auto-cancel") as HTMLInputElement).checked,
    pack_videos_to_archive: (document.getElementById("pack-archive") as HTMLInputElement).checked,
    target_dir: targetDirInput.value.trim() || null,
  };
}

cancelBtn.addEventListener("click", async () => {
  if (!isCompressing) return;
  cancelRequested = true;
  cancelBtn.disabled = true;
  startBtnLabel.textContent = t().cancellingBtn;
  progressStateLabel.textContent = t().stateCancelling;
  try {
    await invoke("cancel_compression");
  } catch (err) {
    console.error("[SmartCompressor] cancel_compression error:", err);
  }
});

async function runQueueLoop() {
  if (isCompressing) return;

  isCompressing = true;
  cancelRequested = false;
  cancelBtn.disabled = false;
  cancelBtn.classList.remove("hidden");
  startBtnLabel.textContent = t().compressingBtn;
  progressDot.className = "status-dot";
  progressStateLabel.textContent = t().stateCompressing;
  statusBanner.classList.add("hidden");

  chartSamples = [];
  lastSamplePushMs = 0;
  speedChartDisplayMax = 50;
  drawUnifiedChart();

  let completedInRun = 0;

  try {
    while (!cancelRequested) {
      const nextItem = queueItems.find((item) => item.status === "pending");
      if (!nextItem) break;

      nextItem.status = "active";
      nextItem.errorMsg = undefined;
      renderFileList();

      progressBar.style.width = "0%";
      progText.textContent = "0.0%";
      etaEl.textContent = "--:--";
      elapsedEl.textContent = "0s";
      processedDataEl.textContent = `0 B / ${formatBytes(nextItem.size)}`;
      lastRawStatusLine = "";
      currentFileEl.textContent = t().startingFile(getBaseName(nextItem.path));

      const settings = readCurrentSettings();

      try {
        const summary = await invoke<CompressionSummary>("start_compression", {
          files: [nextItem.path],
          settings,
        });

        nextItem.status = "done";
        nextItem.savingsPercent = summary.savings_percent;
        nextItem.savedBytes = summary.saved_bytes;
        nextItem.finalBytes = summary.final_bytes;
        nextItem.elapsedText = summary.elapsed;
        nextItem.outputPath = summary.output_path;
        nextItem.isDecompression = summary.is_decompression;
        completedInRun++;
        renderFileList();
      } catch (err) {
        const errText = String(err);
        if (cancelRequested || errText.includes("zrušena uživatelem")) {
          nextItem.status = "pending";
          renderFileList();
          showBanner(t().cancelledMsg, "info", 5500);
          break;
        } else {
          console.error("[SmartCompressor] Item compression error:", err);
          nextItem.status = "error";
          nextItem.errorMsg = errText;
          renderFileList();
          showBanner(t().itemErrorMsg(getBaseName(nextItem.path), errText), "error", 7000);
        }
      }
    }

    if (!cancelRequested && completedInRun > 0) {
      progressDot.className = "status-dot done";
      progressStateLabel.textContent = t().stateDone;
      progressBar.style.width = "100%";
      progText.textContent = "100.0%";
      showBanner(t().queueFinishedMsg(completedInRun), "success", 6000);
    } else if (cancelRequested) {
      progressDot.className = "status-dot idle";
      progressStateLabel.textContent = t().stateCancelled;
    }
  } finally {
    isCompressing = false;
    cancelRequested = false;
    startBtnLabel.textContent = t().startBtn;
    cancelBtn.classList.add("hidden");
    cancelBtn.disabled = false;
    renderFileList();
  }
}

startBtn.addEventListener("click", async () => {
  if (isCompressing) return;
  const pending = queueItems.filter((item) => item.status === "pending");
  if (pending.length === 0) return;

  const tr = t();

  // Safety guard 1: Confirm permanent deletion of originals
  if (deleteOrigCheckbox.checked) {
    const confirmed = await ask(tr.confirmDeleteOrigMsg, {
      title: tr.confirmDeleteOrigTitle,
      kind: "warning",
    });
    if (!confirmed) return;
  }

  // Safety guard 2: Check free disk space on destination volume
  try {
    const destProbe = targetDirInput.value.trim() || pending[0].path;
    const freeBytes = await invoke<number | null>("check_disk_space", {
      targetPath: destProbe,
    });
    if (typeof freeBytes === "number" && freeBytes >= 0) {
      const totalPendingBytes = pending.reduce((sum, item) => sum + item.size, 0);
      const hasExtract = pending.some((item) => item.file_type.includes("rozbalení"));
      const multiplier = hasExtract ? 1.5 : packArchiveCheckbox.checked ? 0.85 : 0.55;
      const estimatedNeeded = Math.round(totalPendingBytes * multiplier);
      if (estimatedNeeded > 50 * 1024 * 1024 && freeBytes < estimatedNeeded) {
        const proceed = await ask(
          tr.lowDiskSpaceMsg(formatBytes(freeBytes), formatBytes(estimatedNeeded)),
          {
            title: tr.lowDiskSpaceTitle,
            kind: "warning",
          }
        );
        if (!proceed) return;
      }
    }
  } catch (err) {
    console.warn("[SmartCompressor] check_disk_space skipped:", err);
  }

  void runQueueLoop();
});

function formatFfmpegStage(stage: string): string {
  const tr = t();
  if (stage === "download_start") return tr.ffmpegStageDownloadStart;
  if (stage.startsWith("download:")) {
    const pct = stage.slice("download:".length);
    return tr.ffmpegStageDownloading(pct);
  }
  if (stage === "extracting") return tr.ffmpegStageExtracting;
  if (stage === "probing") return tr.ffmpegStageProbing;
  if (stage === "done") return tr.ffmpegStageDone;
  return stage;
}

function updateFfmpegDetailsToggleLabel() {
  const tr = t();
  const expanded = !ffmpegDetailsLog.classList.contains("hidden");
  ffmpegDetailsToggle.setAttribute("aria-expanded", expanded ? "true" : "false");
  ffmpegDetailsLabel.textContent = expanded ? tr.ffmpegDetailsHide : tr.ffmpegDetailsShow;
}

ffmpegDetailsToggle.addEventListener("click", () => {
  ffmpegDetailsLog.classList.toggle("hidden");
  updateFfmpegDetailsToggleLabel();
  if (!ffmpegDetailsLog.classList.contains("hidden")) {
    ffmpegDetailsLog.scrollTop = ffmpegDetailsLog.scrollHeight;
  }
});

function appendFfmpegLogLine(line: string) {
  const stamp = new Date().toLocaleTimeString([], {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
  ffmpegDetailsLog.textContent += (ffmpegDetailsLog.textContent ? "\n" : "") + `[${stamp}] ${line}`;
  ffmpegDetailsLog.scrollTop = ffmpegDetailsLog.scrollHeight;
}

function applySystemCapabilities(caps: SystemCapabilities) {
  const isFirstDetection = lastCapabilities === null;
  lastCapabilities = caps;
  const tr = t();
  const prevValue = savedPreferredCodec || (isFirstDetection ? "" : videoCodecSelect.value);
  savedPreferredCodec = null;
  const isOnlyCpu = caps.gpu_vendor === "CPU";

  videoCodecSelect.innerHTML = "";
  caps.encoders.forEach((enc) => {
    const opt = document.createElement("option");
    opt.value = enc.id;
    opt.textContent = translateEncoderLabel(enc, isOnlyCpu);
    if ((prevValue && enc.id === prevValue) || (!prevValue && enc.id === caps.recommended_codec)) {
      opt.selected = true;
    }
    videoCodecSelect.appendChild(opt);
  });

  if (!caps.encoders.some((e) => e.id === videoCodecSelect.value)) {
    videoCodecSelect.value = caps.recommended_codec;
  }

  if (caps.ffmpeg_available) {
    ffmpegBanner.classList.add("hidden");
    ffmpegProgressArea.classList.add("hidden");
    const gpuLabel = caps.gpu_vendor === "CPU" ? tr.gpuCpuOnly : `${caps.gpu_vendor} GPU`;
    hwStatusEl.textContent = `${gpuLabel} • FFmpeg OK`;
    hwStatusEl.className = "header-pill hw-pill ok";
    if (caps.ffmpeg_path) {
      hwStatusEl.title = `FFmpeg: ${caps.ffmpeg_path}`;
    }
  } else {
    ffmpegBanner.classList.remove("hidden");
    hwStatusEl.textContent = tr.ffmpegMissingPill;
    hwStatusEl.className = "header-pill hw-pill warn";
    hwStatusEl.title = tr.installFfmpegBtn;
  }
}

async function initSystemCapabilities() {
  try {
    await listen<FfmpegInstallProgress>("ffmpeg-install-progress", (event) => {
      const { percent, stage, detail } = event.payload;
      lastFfmpegStage = stage;
      ffmpegProgressArea.classList.remove("hidden");
      const clamped = Math.max(0, Math.min(100, percent));
      ffmpegProgressBar.style.width = `${clamped.toFixed(1)}%`;
      ffmpegPercentText.textContent = `${Math.round(clamped)}%`;
      ffmpegStageText.textContent = formatFfmpegStage(stage);
      if (detail) {
        appendFfmpegLogLine(detail);
      }
    });
  } catch (err) {
    console.error("[SmartCompressor] Failed to register ffmpeg-install-progress listener:", err);
  }

  try {
    const caps = await invoke<SystemCapabilities>("detect_system_capabilities");
    applySystemCapabilities(caps);
  } catch (err) {
    console.error("[SmartCompressor] detect_system_capabilities failed:", err);
    hwStatusEl.textContent = t().detectFailed;
    hwStatusEl.className = "header-pill hw-pill warn";
  }
}

installFfmpegBtn.addEventListener("click", async () => {
  if (isInstallingFfmpeg) return;
  isInstallingFfmpeg = true;
  const tr = t();
  installFfmpegBtn.disabled = true;
  installFfmpegBtn.textContent = tr.installingFfmpegBtn;
  ffmpegBannerText.textContent = tr.ffmpegBannerDesc;
  ffmpegDetailsLog.textContent = "";
  lastFfmpegStage = "download_start";
  ffmpegProgressArea.classList.remove("hidden");
  ffmpegProgressBar.style.width = "2%";
  ffmpegPercentText.textContent = "0%";
  ffmpegStageText.textContent = tr.installFfmpegPreparing;
  appendFfmpegLogLine(tr.installFfmpegPreparing);

  try {
    const caps = await invoke<SystemCapabilities>("install_ffmpeg");
    // Ensure first-time install picks the freshly detected best discrete GPU codec
    lastCapabilities = null;
    savedPreferredCodec = null;
    applySystemCapabilities(caps);
    const hwText =
      caps.gpu_vendor === "CPU" ? "CPU (x265)" : `${caps.gpu_vendor} GPU (${caps.recommended_codec})`;
    showBanner(t().installFfmpegSuccess(hwText), "success", 6000);
  } catch (err) {
    console.error("[SmartCompressor] install_ffmpeg failed:", err);
    ffmpegBannerText.textContent = `${err}`;
    appendFfmpegLogLine(`ERROR: ${err}`);
    showBanner(t().installFfmpegFailed(String(err)), "error", 8000);
  } finally {
    isInstallingFfmpeg = false;
    installFfmpegBtn.disabled = false;
    installFfmpegBtn.textContent = t().installFfmpegBtn;
  }
});

// Hidden FFmpeg management action on the top GPU/FFmpeg status pill
hwStatusEl.addEventListener("click", async () => {
  if (!lastCapabilities?.ffmpeg_available || isCompressing || isInstallingFfmpeg) return;
  const tr = t();
  const confirmed = await ask(tr.uninstallFfmpegMsg, {
    title: tr.uninstallFfmpegTitle,
    kind: "warning",
  });
  if (!confirmed) return;

  try {
    const caps = await invoke<SystemCapabilities>("uninstall_ffmpeg");
    lastCapabilities = null;
    savedPreferredCodec = null;
    lastFfmpegStage = "";
    ffmpegProgressArea.classList.add("hidden");
    ffmpegDetailsLog.textContent = "";
    ffmpegDetailsLog.classList.add("hidden");
    updateFfmpegDetailsToggleLabel();
    ffmpegBannerText.textContent = t().ffmpegBannerDesc;
    applySystemCapabilities(caps);
    showBanner(t().uninstallFfmpegSuccess, "info", 5000);
  } catch (err) {
    console.error("[SmartCompressor] uninstall_ffmpeg failed:", err);
    showBanner(t().uninstallFfmpegFailed(String(err)), "error", 7000);
  }
});

async function initUpdateChecker() {
  try {
    const info = await invoke<UpdateInfo>("check_for_updates");
    latestUpdateInfo = info;
    if (info.update_available) {
      updatePill.textContent = t().updateAvailablePill(info.latest_version);
      updatePill.classList.remove("hidden");
    }
  } catch {
    // Silent when offline or before first GitHub release
  }
}

updatePill.addEventListener("click", async () => {
  if (!latestUpdateInfo?.release_url) return;
  try {
    await invoke("open_external_url", { url: latestUpdateInfo.release_url });
  } catch (err) {
    showBanner(`${err}`, "error", 4000);
  }
});

// Boot listeners, restore saved preferences & apply auto-detected system language
restoreSettingsFromStorage();
applyLanguageToDom();
void setupNativeDragDrop();
void setupProgressListener();
void initSystemCapabilities();
void initUpdateChecker();
requestAnimationFrame(drawUnifiedChart);
