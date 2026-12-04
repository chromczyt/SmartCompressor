export type LangCode =
  | "en"
  | "cs"
  | "sk"
  | "de"
  | "pl"
  | "fr"
  | "es"
  | "it"
  | "nl"
  | "pt"
  | "uk"
  | "hu";

export interface LangMeta {
  code: LangCode;
  nativeName: string;
}

export const SUPPORTED_LANGUAGES: LangMeta[] = [
  { code: "en", nativeName: "English" },
  { code: "cs", nativeName: "Čeština" },
  { code: "sk", nativeName: "Slovenčina" },
  { code: "de", nativeName: "Deutsch" },
  { code: "pl", nativeName: "Polski" },
  { code: "fr", nativeName: "Français" },
  { code: "es", nativeName: "Español" },
  { code: "it", nativeName: "Italiano" },
  { code: "nl", nativeName: "Nederlands" },
  { code: "pt", nativeName: "Português" },
  { code: "uk", nativeName: "Українська" },
  { code: "hu", nativeName: "Magyar" },
];

export interface Translations {
  detectingGpu: string;
  gpuCpuOnly: string;
  ffmpegMissingPill: string;
  detectFailed: string;
  startBtn: string;
  compressingBtn: string;
  cancellingBtn: string;
  cancelBtn: string;
  ffmpegBannerTitle: string;
  ffmpegBannerDesc: string;
  installFfmpegBtn: string;
  installingFfmpegBtn: string;
  installFfmpegPreparing: string;
  installFfmpegSuccess: (hw: string) => string;
  installFfmpegFailed: (err: string) => string;
  ffmpegDetailsShow: string;
  ffmpegDetailsHide: string;
  ffmpegStageDownloadStart: string;
  ffmpegStageDownloading: (pct: string) => string;
  ffmpegStageExtracting: string;
  ffmpegStageProbing: string;
  ffmpegStageDone: string;
  uninstallFfmpegTitle: string;
  uninstallFfmpegMsg: string;
  uninstallFfmpegSuccess: string;
  uninstallFfmpegFailed: (err: string) => string;
  dropTitle: string;
  dropHint: string;
  browseFiles: string;
  browseFolders: string;
  dialogFilesTitle: string;
  dialogFoldersTitle: string;
  dialogTargetTitle: string;
  queueTitle: string;
  clearDone: string;
  clearAll: string;
  emptyQueue: string;
  doneSection: (count: number) => string;
  badgeRunning: string;
  badgeDone: (sav: string, dur: string) => string;
  badgeError: string;
  badgeVideo: string;
  badgeFolder: string;
  badgeVideoFolder: (count: string) => string;
  badgeUncompressed: string;
  badgeAlreadyCompressed: string;
  badgeDecompressTar: string;
  badgeDecompressZst: string;
  badgeExtracted: (size: string, dur: string) => string;
  openInExplorerTitle: string;
  updateAvailablePill: (ver: string) => string;
  confirmDeleteOrigTitle: string;
  confirmDeleteOrigMsg: string;
  lowDiskSpaceTitle: string;
  lowDiskSpaceMsg: (free: string, needed: string) => string;
  removeItemTitle: string;
  queueSummary: (count: number, size: string) => string;
  addedToRunningQueue: (count: number) => string;
  addedToQueue: (count: number) => string;
  alreadyInQueue: string;
  noValidFiles: string;
  analyzeError: (err: string) => string;
  speedLabel: string;
  peakLabel: string;
  savingsLabel: string;
  windowBadge: string;
  stateReady: string;
  stateCompressing: string;
  stateCancelling: string;
  stateDone: string;
  stateCancelled: string;
  etaLabel: string;
  elapsedLabel: string;
  rawDataLabel: string;
  savedVolumeLabel: string;
  initialFileHint: string;
  startingFile: (name: string) => string;
  calculating: string;
  chartEmptyHint: string;
  chartNow: string;
  tooltipNow: string;
  tooltipAgoMin: (m: number, s: string) => string;
  tooltipAgoSec: (s: number) => string;
  tooltipSpeed: string;
  tooltipSavings: string;
  settingsTitle: string;
  videoCodecLabel: string;
  detectingEncoders: string;
  recommendedTag: string;
  defaultTag: string;
  videoQualityLabel: string;
  qualityHigh: string;
  qualityBalanced: string;
  qualityCompact: string;
  qualityTipHigh: string;
  qualityTipBalanced: string;
  qualityTipCompact: string;
  statusPackedInto: (name: string) => string;
  statusCreatedArchives: (count: string) => string;
  statusDoneWithSkipped: (count: string) => string;
  statusExtractedDone: string;
  statusExtractedTo: string;
  statusExtracting: string;
  statusPackingFolder: string;
  statusFinalPacking: string;
  statusPackingInto: (archive: string, file: string) => string;
  statusFinalizing: string;
  statusSkippedSmall: (pct: string, name: string) => string;
  parallelTag: string;
  doneShort: string;
  gpuConcurrencyLabel: string;
  concurrencyAuto: string;
  concurrency2: string;
  concurrency3: string;
  concurrency4: string;
  concurrency1: string;
  dataLevelLabel: string;
  levelFast: string;
  levelBalanced: string;
  levelUltra: string;
  cpuThreadsLabel: string;
  threadsFormat: (n: number) => string;
  targetDirLabel: string;
  targetDirMuted: string;
  targetDirPlaceholder: string;
  browseTargetBtn: string;
  languageLabel: string;
  languageAuto: (detectedName: string) => string;
  togglePackTitle: string;
  togglePackDesc: string;
  toggleAutoCancelTitle: string;
  toggleAutoCancelDesc: string;
  toggleBgTitle: string;
  toggleBgDesc: string;
  toggleDeleteTitle: string;
  toggleDeleteDesc: string;
  priorityBgMsg: string;
  priorityNormalMsg: string;
  queueFinishedMsg: (count: number) => string;
  cancelledMsg: string;
  itemErrorMsg: (name: string, err: string) => string;
  dialogOpenFilesErr: (err: string) => string;
  dialogOpenFoldersErr: (err: string) => string;
  dialogOpenTargetErr: (err: string) => string;
}

const en: Translations = {
  detectingGpu: "Detecting GPU…",
  gpuCpuOnly: "CPU only",
  ffmpegMissingPill: "FFmpeg missing",
  detectFailed: "Detection failed",
  startBtn: "Start Compression",
  compressingBtn: "Compressing…",
  cancellingBtn: "Cancelling…",
  cancelBtn: "Cancel",
  ffmpegBannerTitle: "FFmpeg not found",
  ffmpegBannerDesc:
    "FFmpeg is required for GPU video compression. Click to automatically download and install it (~90 MB, no admin rights needed).",
  installFfmpegBtn: "Auto-Install FFmpeg",
  installingFfmpegBtn: "Installing FFmpeg…",
  installFfmpegPreparing: "Preparing FFmpeg Essentials download…",
  installFfmpegSuccess: (hw) => `FFmpeg installed! Detected: ${hw}.`,
  installFfmpegFailed: (err) => `FFmpeg installation failed: ${err}`,
  ffmpegDetailsShow: "Details",
  ffmpegDetailsHide: "Hide details",
  ffmpegStageDownloadStart: "Connecting to FFmpeg mirror…",
  ffmpegStageDownloading: (pct) => `Downloading FFmpeg Essentials (${pct}%)…`,
  ffmpegStageExtracting: "Extracting ffmpeg.exe & ffprobe.exe…",
  ffmpegStageProbing: "Detecting hardware GPU encoders…",
  ffmpegStageDone: "FFmpeg installed and ready!",
  uninstallFfmpegTitle: "Uninstall FFmpeg",
  uninstallFfmpegMsg:
    "Do you want to uninstall FFmpeg? After uninstalling, you will see the option to reinstall it with one click.",
  uninstallFfmpegSuccess: "FFmpeg uninstalled. You can reinstall it anytime from the banner above.",
  uninstallFfmpegFailed: (err) => `Failed to uninstall FFmpeg: ${err}`,
  dropTitle: "Drag & drop files or folders here",
  dropHint: "Videos, documents, or entire directories — you can keep adding items while running",
  browseFiles: "Files",
  browseFolders: "Folders",
  dialogFilesTitle: "Select files to compress",
  dialogFoldersTitle: "Select folders to compress",
  dialogTargetTitle: "Select destination folder",
  queueTitle: "Compression Queue",
  clearDone: "Clear done",
  clearAll: "Clear all",
  emptyQueue: "No files or folders selected yet.",
  doneSection: (count) => `Done (${count})`,
  badgeRunning: "Running…",
  badgeDone: (sav, dur) => `Done • ${sav} • ${dur}`,
  badgeError: "Error",
  badgeVideo: "Video",
  badgeFolder: "Folder",
  badgeVideoFolder: (count) => `Video folder (${count}× GPU)`,
  badgeUncompressed: "Uncompressed data",
  badgeAlreadyCompressed: "Compressed archive",
  badgeDecompressTar: "Extract (.tar.zst)",
  badgeDecompressZst: "Extract (.zst)",
  badgeExtracted: (size, dur) => `Extracted • ${size} • ${dur}`,
  openInExplorerTitle: "Show in folder",
  updateAvailablePill: (ver) => `Update v${ver} ↗`,
  confirmDeleteOrigTitle: "Confirm deleting originals",
  confirmDeleteOrigMsg:
    "Delete original is enabled! Source files/folders will be permanently deleted after successful compression. Continue?",
  lowDiskSpaceTitle: "Low free disk space",
  lowDiskSpaceMsg: (free, needed) =>
    `Destination drive has only ${free} free, while the queue may need around ${needed}. Continue anyway?`,
  removeItemTitle: "Remove from list",
  queueSummary: (count, size) => `${count} ${count === 1 ? "item" : "items"} • ${size}`,
  addedToRunningQueue: (count) =>
    `Added to active queue (+${count}) — will start automatically after current item.`,
  addedToQueue: (count) => `Added to queue: ${count} ${count === 1 ? "item" : "items"}`,
  alreadyInQueue: "Selected items are already in the queue.",
  noValidFiles: "No valid files or folders found.",
  analyzeError: (err) => `Error analyzing items: ${err}`,
  speedLabel: "Speed (10s)",
  peakLabel: "Peak",
  savingsLabel: "Space saved",
  windowBadge: "2 min • hover",
  stateReady: "Ready",
  stateCompressing: "Compressing",
  stateCancelling: "Cancelling & cleaning…",
  stateDone: "Completed",
  stateCancelled: "Cancelled",
  etaLabel: "Time remaining (ETA)",
  elapsedLabel: "Elapsed time",
  rawDataLabel: "Raw data",
  savedVolumeLabel: "Space saved",
  initialFileHint: "Add files or folders and click Start Compression in the top bar.",
  startingFile: (name) => `Starting: ${name}…`,
  calculating: "Calculating…",
  chartEmptyHint: "Live 2-minute speed & space-saved graph",
  chartNow: "Now",
  tooltipNow: "Just now",
  tooltipAgoMin: (m, s) => `${m}m ${s}s ago`,
  tooltipAgoSec: (s) => `${s}s ago`,
  tooltipSpeed: "Speed:",
  tooltipSavings: "Saved:",
  settingsTitle: "Compression Settings",
  videoCodecLabel: "Video codec",
  detectingEncoders: "Detecting available GPU encoders…",
  recommendedTag: "Recommended",
  defaultTag: "Default",
  videoQualityLabel: "Video quality",
  qualityHigh: "High (CQP 22)",
  qualityBalanced: "Balanced (CQP 26)",
  qualityCompact: "Compact (CQP 30)",
  qualityTipHigh:
    "<strong>High (22):</strong> Almost identical to the original — best for YouTube, editing, or favorite clips (~40–55% smaller).",
  qualityTipBalanced:
    "<strong>Balanced (26):</strong> Best all-rounder — sharp picture and big space savings (~60–70% smaller).",
  qualityTipCompact:
    "<strong>Compact (30):</strong> Smallest files for archiving lots of recordings — slight softening in fast motion (~75–80% smaller).",
  statusPackedInto: (name) => `Completed — packed into ${name}`,
  statusCreatedArchives: (count) => `Completed — created ${count} archive(s) (.tar.zst)`,
  statusDoneWithSkipped: (count) => `Completed (${count} skipped with savings < 5%)`,
  statusExtractedDone: "Extraction completed",
  statusExtractedTo: "Extracted to:",
  statusExtracting: "Extracting:",
  statusPackingFolder: "Packing folder:",
  statusFinalPacking: "Final archive packing:",
  statusPackingInto: (archive, file) => `Packing into ${archive}: ${file}`,
  statusFinalizing: "Finalizing & saving:",
  statusSkippedSmall: (pct, name) => `Skipped (savings ${pct}% < 5%): ${name}`,
  parallelTag: "parallel",
  doneShort: "done",
  gpuConcurrencyLabel: "Parallel GPU videos",
  concurrencyAuto: "Auto (Dynamic 2–4)",
  concurrency2: "2 videos at once (Recommended)",
  concurrency3: "3 videos at once",
  concurrency4: "4 videos at once",
  concurrency1: "1 video (Sequential)",
  dataLevelLabel: "Data compression level (.zst)",
  levelFast: "Fast (-3)",
  levelBalanced: "Balanced (-10)",
  levelUltra: "Ultra (-19)",
  cpuThreadsLabel: "CPU threads",
  threadsFormat: (n) => `${n} ${n === 1 ? "thread" : "threads"}`,
  targetDirLabel: "Destination folder",
  targetDirMuted: "(leave empty to save next to original)",
  targetDirPlaceholder: "e.g. D:\\Archive\\Compressed",
  browseTargetBtn: "Choose folder",
  languageLabel: "Language",
  languageAuto: (d) => `Auto (System: ${d})`,
  togglePackTitle: "Pack videos into archive (.tar.zst)",
  togglePackDesc: "Bundle everything into one file at the end",
  toggleAutoCancelTitle: "Smart skip (< 5%)",
  toggleAutoCancelDesc: "Discard output if space savings are too small",
  toggleBgTitle: "Background priority",
  toggleBgDesc: "Uses fewer resources so your PC stays smooth while you work or game",
  toggleDeleteTitle: "Delete original",
  toggleDeleteDesc: "Remove source after successful compression",
  priorityBgMsg: "Priority switched live to Background (Below Normal) — includes running FFmpeg.",
  priorityNormalMsg: "Priority switched live back to Normal (full speed).",
  queueFinishedMsg: (count) =>
    `Queue completed! Processed: ${count} ${count === 1 ? "item" : "items"}.`,
  cancelledMsg: "Compression cancelled and incomplete temporary files were removed.",
  itemErrorMsg: (name, err) => `Error on ${name}: ${err}`,
  dialogOpenFilesErr: (err) => `Failed to open file dialog: ${err}`,
  dialogOpenFoldersErr: (err) => `Failed to open folder dialog: ${err}`,
  dialogOpenTargetErr: (err) => `Failed to choose destination folder: ${err}`,
};

const cs: Translations = {
  detectingGpu: "Detekuji GPU…",
  gpuCpuOnly: "Pouze CPU",
  ffmpegMissingPill: "FFmpeg chybí",
  detectFailed: "Detekce selhala",
  startBtn: "Spustit kompresi",
  compressingBtn: "Probíhá komprese…",
  cancellingBtn: "Ruším…",
  cancelBtn: "Zrušit",
  ffmpegBannerTitle: "FFmpeg není nalezen",
  ffmpegBannerDesc:
    "Pro GPU kompresi videí je potřeba FFmpeg. Kliknutím se automaticky stáhne a nainstaluje (~90 MB, bez nutnosti práv správce).",
  installFfmpegBtn: "Automaticky doinstalovat FFmpeg",
  installingFfmpegBtn: "Instaluji FFmpeg…",
  installFfmpegPreparing: "Připravuji stažení FFmpeg Essentials…",
  installFfmpegSuccess: (hw) => `FFmpeg nainstalován! Detekováno: ${hw}.`,
  installFfmpegFailed: (err) => `Instalace FFmpeg selhala: ${err}`,
  ffmpegDetailsShow: "Detaily",
  ffmpegDetailsHide: "Skrýt detaily",
  ffmpegStageDownloadStart: "Připojuji se ke stahování FFmpeg…",
  ffmpegStageDownloading: (pct) => `Stahuji FFmpeg Essentials (${pct} %)…`,
  ffmpegStageExtracting: "Rozbaluji ffmpeg.exe a ffprobe.exe…",
  ffmpegStageProbing: "Testuji dostupné GPU kodéry…",
  ffmpegStageDone: "FFmpeg nainstalován a připraven!",
  uninstallFfmpegTitle: "Odinstalovat FFmpeg",
  uninstallFfmpegMsg:
    "Chceš odinstalovat FFmpeg? Po odinstalování se zobrazí možnost ho kdykoli znovu jedním kliknutím doinstalovat.",
  uninstallFfmpegSuccess: "FFmpeg byl odinstalován. Můžeš ho kdykoli znovu doinstalovat tlačítkem nahoře.",
  uninstallFfmpegFailed: (err) => `Odinstalace FFmpeg selhala: ${err}`,
  dropTitle: "Přetáhněte soubory nebo složky sem",
  dropHint: "Videa, dokumenty i celé adresáře — položky můžete přidávat i za běhu komprese",
  browseFiles: "Soubory",
  browseFolders: "Složky",
  dialogFilesTitle: "Vybrat soubory ke kompresi",
  dialogFoldersTitle: "Vybrat složky ke kompresi",
  dialogTargetTitle: "Vybrat cílovou složku",
  queueTitle: "Fronta ke kompresi",
  clearDone: "Vyčistit hotové",
  clearAll: "Vyčistit vše",
  emptyQueue: "Zatím nejsou vybrány žádné soubory ani složky.",
  doneSection: (count) => `Hotovo (${count})`,
  badgeRunning: "Probíhá…",
  badgeDone: (sav, dur) => `Hotovo • ${sav} • ${dur}`,
  badgeError: "Chyba",
  badgeVideo: "Video",
  badgeFolder: "Složka",
  badgeVideoFolder: (count) => `Složka videí (${count}× GPU)`,
  badgeUncompressed: "Nekomprimovaná data",
  badgeAlreadyCompressed: "Již komprimovaný archiv",
  badgeDecompressTar: "Rozbalit (.tar.zst)",
  badgeDecompressZst: "Rozbalit (.zst)",
  badgeExtracted: (size, dur) => `Rozbaleno • ${size} • ${dur}`,
  openInExplorerTitle: "Otevřít ve složce",
  updateAvailablePill: (ver) => `Nová verze v${ver} ↗`,
  confirmDeleteOrigTitle: "Potvrdit mazání originálů",
  confirmDeleteOrigMsg:
    "Máš zapnuté 'Smazat originál'! Zdrojové soubory/složky budou po úspěšné kompresi trvale smazány. Opravdu pokračovat?",
  lowDiskSpaceTitle: "Málo volného místa na disku",
  lowDiskSpaceMsg: (free, needed) =>
    `Na cílovém disku zbývá jen ${free} volného místa, ale fronta může potřebovat zhruba ${needed}. Přesto pokračovat?`,
  removeItemTitle: "Odebrat ze seznamu",
  queueSummary: (count, size) =>
    `${count} ${count === 1 ? "položka" : count >= 2 && count <= 4 ? "položky" : "položek"} • ${size}`,
  addedToRunningQueue: (count) =>
    `Přidáno do běžící fronty (+${count}) — spustí se automaticky po dokončení aktuální položky.`,
  addedToQueue: (count) =>
    `Přidáno do fronty: ${count} ${count === 1 ? "položka" : count < 5 ? "položky" : "položek"}`,
  alreadyInQueue: "Vybrané položky už čekají ve frontě.",
  noValidFiles: "Žádné platné soubory nebo složky nebyly nalezeny.",
  analyzeError: (err) => `Chyba při analýze položek: ${err}`,
  speedLabel: "Rychlost (10s)",
  peakLabel: "Špička",
  savingsLabel: "Ušetřené místo",
  windowBadge: "2 min • najeď myší",
  stateReady: "Připraveno",
  stateCompressing: "Komprimuji",
  stateCancelling: "Ruším a uklízím…",
  stateDone: "Dokončeno",
  stateCancelled: "Zrušeno",
  etaLabel: "Zbývající čas (ETA)",
  elapsedLabel: "Uplynulý čas",
  rawDataLabel: "Raw data",
  savedVolumeLabel: "Ušetřený objem",
  initialFileHint: "Přidej soubory nebo složky a klikni na Spustit kompresi v horní liště.",
  startingFile: (name) => `Spouštím: ${name}…`,
  calculating: "Počítám…",
  chartEmptyHint: "Živý 2minutový graf rychlosti a úspory místa",
  chartNow: "Teď",
  tooltipNow: "Právě teď",
  tooltipAgoMin: (m, s) => `Před ${m}m ${s}s`,
  tooltipAgoSec: (s) => `Před ${s}s`,
  tooltipSpeed: "Rychlost:",
  tooltipSavings: "Úspora:",
  settingsTitle: "Nastavení komprese",
  videoCodecLabel: "Video kodek",
  detectingEncoders: "Detekuji dostupné GPU kodéry…",
  recommendedTag: "Doporučeno",
  defaultTag: "Výchozí",
  videoQualityLabel: "Kvalita videa",
  qualityHigh: "Vysoká (CQP 22)",
  qualityBalanced: "Vyvážená (CQP 26)",
  qualityCompact: "Úsporná (CQP 30)",
  qualityTipHigh:
    "<strong>Vysoká (22):</strong> Prakticky k nerozeznání od originálu — ideální na YouTube, střih nebo nejlepší klipy (cca o 40–55 % menší).",
  qualityTipBalanced:
    "<strong>Vyvážená (26):</strong> Zlatý střed pro většinu videí — ostrý obraz a velká úspora místa (cca o 60–70 % menší).",
  qualityTipCompact:
    "<strong>Úsporná (30):</strong> Nejmenší soubory na archivaci hromady záznamů — lehce měkčí obraz v rychlém pohybu (cca o 75–80 % menší).",
  statusPackedInto: (name) => `Dokončeno — zabaleno do ${name}`,
  statusCreatedArchives: (count) => `Dokončeno — vytvořeno ${count} archivů (.tar.zst)`,
  statusDoneWithSkipped: (count) => `Dokončeno (${count} položek přeskočeno kvůli úspoře < 5 %)`,
  statusExtractedDone: "Rozbalení dokončeno",
  statusExtractedTo: "Rozbaleno do:",
  statusExtracting: "Rozbaluji:",
  statusPackingFolder: "Balení složky:",
  statusFinalPacking: "Finální balení do archivu:",
  statusPackingInto: (archive, file) => `Balím do ${archive}: ${file}`,
  statusFinalizing: "Dokončuji a ukládám:",
  statusSkippedSmall: (pct, name) => `Přeskočeno (úspora ${pct}% < 5%): ${name}`,
  parallelTag: "paralelně",
  doneShort: "hotovo",
  gpuConcurrencyLabel: "Paralelní GPU videa",
  concurrencyAuto: "Auto (Dynamicky 2–4)",
  concurrency2: "2 videa najednou (Doporučeno)",
  concurrency3: "3 videa najednou",
  concurrency4: "4 videa najednou",
  concurrency1: "1 video (Sekvenčně)",
  dataLevelLabel: "Úroveň datové komprese (.zst)",
  levelFast: "Rychlá (-3)",
  levelBalanced: "Vyvážená (-10)",
  levelUltra: "Ultra (-19)",
  cpuThreadsLabel: "Počet vláken CPU",
  threadsFormat: (n) => (n === 1 ? "1 vlákno" : n >= 2 && n <= 4 ? `${n} vlákna` : `${n} vláken`),
  targetDirLabel: "Cílová složka",
  targetDirMuted: "(ponechte prázdné pro uložení vedle originálu)",
  targetDirPlaceholder: "Např. D:\\Archiv\\Komprimované",
  browseTargetBtn: "Vybrat složku",
  languageLabel: "Jazyk aplikace",
  languageAuto: (d) => `Auto (Systém: ${d})`,
  togglePackTitle: "Zabalit videa do archivu (.tar.zst)",
  togglePackDesc: "Na konci spojit vše do jednoho souboru",
  toggleAutoCancelTitle: "Chytré zrušení (< 5 %)",
  toggleAutoCancelDesc: "Zahodit výstup, pokud je úspora malá",
  toggleBgTitle: "Priorita na pozadí",
  toggleBgDesc: "Šetří výkon PC, abys mohl plynule pracovat nebo hrát",
  toggleDeleteTitle: "Smazat originál",
  toggleDeleteDesc: "Odstranit zdroj po úspěšné kompresi",
  priorityBgMsg: "Priorita přepnuta živě na pozadí (Below Normal) — platí i pro běžící FFmpeg.",
  priorityNormalMsg: "Priorita přepnuta živě zpět na Normální (plný výkon).",
  queueFinishedMsg: (count) =>
    `Fronta dokončena! Zpracováno: ${count} ${count === 1 ? "položka" : count < 5 ? "položky" : "položek"}.`,
  cancelledMsg: "Komprese byla zrušena a neúplné dočasné soubory byly smazány.",
  itemErrorMsg: (name, err) => `Chyba u ${name}: ${err}`,
  dialogOpenFilesErr: (err) => `Nepodařilo se otevřít výběr souborů: ${err}`,
  dialogOpenFoldersErr: (err) => `Nepodařilo se otevřít výběr složek: ${err}`,
  dialogOpenTargetErr: (err) => `Nepodařilo se vybrat cílovou složku: ${err}`,
};

const sk: Translations = {
  ...cs,
  detectingGpu: "Detegujem GPU…",
  gpuCpuOnly: "Iba CPU",
  ffmpegMissingPill: "FFmpeg chýba",
  detectFailed: "Detekcia zlyhala",
  startBtn: "Spustiť kompresiu",
  compressingBtn: "Prebieha kompresia…",
  cancellingBtn: "Ruším…",
  cancelBtn: "Zrušiť",
  ffmpegBannerTitle: "FFmpeg sa nenašiel",
  ffmpegBannerDesc:
    "Pre GPU kompresiu videí je potrebný FFmpeg. Kliknutím sa automaticky stiahne a nainštaluje (~90 MB, bez práv správcu).",
  installFfmpegBtn: "Automaticky doinštalovať FFmpeg",
  installingFfmpegBtn: "Inštalujem FFmpeg…",
  installFfmpegPreparing: "Pripravujem stiahnutie FFmpeg Essentials…",
  installFfmpegSuccess: (hw) => `FFmpeg nainštalovaný! Detegované: ${hw}.`,
  installFfmpegFailed: (err) => `Inštalácia FFmpeg zlyhala: ${err}`,
  ffmpegDetailsShow: "Detaily",
  ffmpegDetailsHide: "Skryť detaily",
  ffmpegStageDownloadStart: "Pripájam sa na stiahnutie FFmpeg…",
  ffmpegStageDownloading: (pct) => `Sťahujem FFmpeg Essentials (${pct} %)…`,
  ffmpegStageExtracting: "Rozbaľujem ffmpeg.exe a ffprobe.exe…",
  ffmpegStageProbing: "Testujem dostupné GPU kodéry…",
  ffmpegStageDone: "FFmpeg nainštalovaný a pripravený!",
  uninstallFfmpegTitle: "Odinštalovať FFmpeg",
  uninstallFfmpegMsg:
    "Chceš odinštalovať FFmpeg? Po odinštalovaní sa zobrazí možnosť kedykoľvek ho jedným kliknutím znova doinštalovať.",
  uninstallFfmpegSuccess: "FFmpeg bol odinštalovaný. Môžeš ho kedykoľvek znova doinštalovať tlačidlom hore.",
  uninstallFfmpegFailed: (err) => `Odinštalovanie FFmpeg zlyhalo: ${err}`,
  dropTitle: "Pretiahnite súbory alebo priečinky sem",
  dropHint: "Videá, dokumenty aj celé priečinky — položky môžete pridávať aj počas behu",
  browseFiles: "Súbory",
  browseFolders: "Priečinky",
  dialogFilesTitle: "Vybrať súbory na kompresiu",
  dialogFoldersTitle: "Vybrať priečinky na kompresiu",
  dialogTargetTitle: "Vybrať cieľový priečinok",
  queueTitle: "Front na kompresiu",
  clearDone: "Vyčistiť hotové",
  clearAll: "Vyčistiť všetko",
  emptyQueue: "Zatiaľ nie sú vybrané žiadne súbory ani priečinky.",
  badgeRunning: "Prebieha…",
  badgeFolder: "Priečinok",
  badgeVideoFolder: (count) => `Priečinok videí (${count}× GPU)`,
  badgeUncompressed: "Nekomprimované dáta",
  badgeAlreadyCompressed: "Už komprimovaný archív",
  badgeDecompressTar: "Rozbaliť (.tar.zst)",
  badgeDecompressZst: "Rozbaliť (.zst)",
  badgeExtracted: (size, dur) => `Rozbalené • ${size} • ${dur}`,
  openInExplorerTitle: "Otvoriť v priečinku",
  updateAvailablePill: (ver) => `Nová verzia v${ver} ↗`,
  confirmDeleteOrigTitle: "Potvrdiť zmazanie originálov",
  confirmDeleteOrigMsg:
    "Máš zapnuté 'Zmazať originál'! Zdrojové súbory/priečinky budú po úspešnej kompresii natrvalo zmazané. Naozaj pokračovať?",
  lowDiskSpaceTitle: "Málo voľného miesta na disku",
  lowDiskSpaceMsg: (free, needed) =>
    `Na cieľovom disku ostáva len ${free}, ale front môže potrebovať približne ${needed}. Napriek tomu pokračovať?`,
  removeItemTitle: "Odstrániť zo zoznamu",
  addedToRunningQueue: (count) =>
    `Pridané do bežiaceho frontu (+${count}) — spustí sa automaticky po dokončení aktuálnej položky.`,
  addedToQueue: (count) =>
    `Pridané do frontu: ${count} ${count === 1 ? "položka" : count < 5 ? "položky" : "položiek"}`,
  alreadyInQueue: "Vybrané položky už čakajú vo fronte.",
  noValidFiles: "Nenašli sa žiadne platné súbory ani priečinky.",
  analyzeError: (err) => `Chyba pri analýze položiek: ${err}`,
  speedLabel: "Rýchlosť (10s)",
  savingsLabel: "Ušetrené miesto",
  windowBadge: "2 min • prejdi myšou",
  stateReady: "Pripravené",
  stateCompressing: "Komprimujem",
  stateCancelling: "Ruším a upratujem…",
  stateDone: "Dokončené",
  stateCancelled: "Zrušené",
  etaLabel: "Zostávajúci čas (ETA)",
  elapsedLabel: "Uplynulý čas",
  savedVolumeLabel: "Ušetrený objem",
  initialFileHint: "Pridaj súbory alebo priečinky a klikni na Spustiť kompresiu v hornej lište.",
  startingFile: (name) => `Spúšťam: ${name}…`,
  calculating: "Počítam…",
  chartEmptyHint: "Živý 2-minútový graf rýchlosti a úspory miesta",
  chartNow: "Teraz",
  tooltipNow: "Práve teraz",
  tooltipSpeed: "Rýchlosť:",
  settingsTitle: "Nastavenia kompresie",
  videoCodecLabel: "Video kodek",
  detectingEncoders: "Detegujem dostupné GPU kodéry…",
  recommendedTag: "Odporúčané",
  defaultTag: "Predvolené",
  videoQualityLabel: "Kvalita videa",
  qualityHigh: "Vysoká (CQP 22)",
  qualityBalanced: "Vyvážená (CQP 26)",
  qualityCompact: "Úsporná (CQP 30)",
  qualityTipHigh:
    "<strong>Vysoká (22):</strong> Prakticky na nerozoznanie od originálu — ideálne na YouTube, strih alebo najlepšie klipy (cca o 40–55 % menšie).",
  qualityTipBalanced:
    "<strong>Vyvážená (26):</strong> Zlatá stredná cesta — ostrý obraz a veľká úspora miesta (cca o 60–70 % menšie).",
  qualityTipCompact:
    "<strong>Úsporná (30):</strong> Najmenšie súbory na archiváciu záznamov — mierne mäkší obraz v rýchlom pohybe (cca o 75–80 % menšie).",
  statusPackedInto: (name) => `Dokončené — zabalené do ${name}`,
  statusExtractedDone: "Rozbalenie dokončené",
  statusExtractedTo: "Rozbalené do:",
  statusExtracting: "Rozbaľujem:",
  statusPackingFolder: "Balenie priečinka:",
  statusFinalPacking: "Finálne balenie do archívu:",
  statusPackingInto: (archive, file) => `Balím do ${archive}: ${file}`,
  statusFinalizing: "Dokončujem a ukladám:",
  parallelTag: "paralelne",
  doneShort: "hotovo",
  gpuConcurrencyLabel: "Paralelné GPU videá",
  concurrencyAuto: "Auto (Dynamicky 2–4)",
  concurrency2: "2 videá naraz (Odporúčané)",
  concurrency3: "3 videá naraz",
  concurrency4: "4 videá naraz",
  concurrency1: "1 video (Sekvenčne)",
  dataLevelLabel: "Úroveň dátovej kompresie (.zst)",
  levelFast: "Rýchla (-3)",
  levelBalanced: "Vyvážená (-10)",
  levelUltra: "Ultra (-19)",
  cpuThreadsLabel: "Počet vlákien CPU",
  threadsFormat: (n) => (n === 1 ? "1 vlákno" : n >= 2 && n <= 4 ? `${n} vlákna` : `${n} vlákien`),
  targetDirLabel: "Cieľový priečinok",
  targetDirMuted: "(nechajte prázdne pre uloženie vedľa originálu)",
  targetDirPlaceholder: "Napr. D:\\Archiv\\Komprimovane",
  browseTargetBtn: "Vybrať priečinok",
  languageLabel: "Jazyk aplikácie",
  languageAuto: (d) => `Auto (Systém: ${d})`,
  togglePackTitle: "Zabaliť videá do archívu (.tar.zst)",
  togglePackDesc: "Na konci spojiť všetko do jedného súboru",
  toggleAutoCancelTitle: "Chytré zrušenie (< 5 %)",
  toggleAutoCancelDesc: "Zahodiť výstup, ak je úspora malá",
  toggleBgTitle: "Priorita na pozadí",
  toggleBgDesc: "Šetrí výkon PC, aby si mohol plynule pracovať alebo hrať",
  toggleDeleteTitle: "Zmazať originál",
  toggleDeleteDesc: "Odstrániť zdroj po úspešnej kompresii",
  priorityBgMsg: "Priorita prepnutá živo na pozadie (Below Normal) — platí aj pre bežiaci FFmpeg.",
  priorityNormalMsg: "Priorita prepnutá živo späť na Normálnu (plný výkon).",
  queueFinishedMsg: (count) =>
    `Front dokončený! Spracované: ${count} ${count === 1 ? "položka" : count < 5 ? "položky" : "položiek"}.`,
  cancelledMsg: "Kompresia bola zrušená a neúplné dočasné súbory boli zmazané.",
  itemErrorMsg: (name, err) => `Chyba pri ${name}: ${err}`,
  dialogOpenFilesErr: (err) => `Nepodarilo sa otvoriť výber súborov: ${err}`,
  dialogOpenFoldersErr: (err) => `Nepodarilo sa otvoriť výber priečinkov: ${err}`,
  dialogOpenTargetErr: (err) => `Nepodarilo sa vybrať cieľový priečinok: ${err}`,
};

const de: Translations = {
  ...en,
  detectingGpu: "GPU wird erkannt…",
  gpuCpuOnly: "Nur CPU",
  ffmpegMissingPill: "FFmpeg fehlt",
  detectFailed: "Erkennung fehlgeschlagen",
  startBtn: "Komprimierung starten",
  compressingBtn: "Komprimiert…",
  cancellingBtn: "Wird abgebrochen…",
  cancelBtn: "Abbrechen",
  ffmpegBannerTitle: "FFmpeg nicht gefunden",
  ffmpegBannerDesc:
    "Für GPU-Videokomprimierung wird FFmpeg benötigt. Per Klick automatisch herunterladen und installieren (~90 MB, ohne Adminrechte).",
  installFfmpegBtn: "FFmpeg automatisch installieren",
  installingFfmpegBtn: "Installiere FFmpeg…",
  installFfmpegPreparing: "Lade FFmpeg Essentials herunter…",
  installFfmpegSuccess: (hw) => `FFmpeg installiert! Erkannt: ${hw}.`,
  installFfmpegFailed: (err) => `FFmpeg-Installation fehlgeschlagen: ${err}`,
  dropTitle: "Dateien oder Ordner hierher ziehen",
  dropHint: "Videos, Dokumente oder ganze Ordner — auch während der Komprimierung hinzufügbar",
  browseFiles: "Dateien",
  browseFolders: "Ordner",
  dialogFilesTitle: "Dateien zum Komprimieren auswählen",
  dialogFoldersTitle: "Ordner zum Komprimieren auswählen",
  dialogTargetTitle: "Zielordner auswählen",
  queueTitle: "Warteschlange",
  clearDone: "Fertige entfernen",
  clearAll: "Alle entfernen",
  emptyQueue: "Noch keine Dateien oder Ordner ausgewählt.",
  doneSection: (c) => `Fertig (${c})`,
  badgeRunning: "Läuft…",
  badgeDone: (sav, dur) => `Fertig • ${sav} • ${dur}`,
  badgeError: "Fehler",
  badgeFolder: "Ordner",
  badgeVideoFolder: (c) => `Video-Ordner (${c}× GPU)`,
  badgeUncompressed: "Unkomprimierte Daten",
  badgeAlreadyCompressed: "Komprimiertes Archiv",
  badgeDecompressTar: "Entpacken (.tar.zst)",
  badgeDecompressZst: "Entpacken (.zst)",
  badgeExtracted: (size, dur) => `Entpackt • ${size} • ${dur}`,
  openInExplorerTitle: "Im Ordner anzeigen",
  updateAvailablePill: (ver) => `Update v${ver} ↗`,
  removeItemTitle: "Aus Liste entfernen",
  queueSummary: (c, s) => `${c} ${c === 1 ? "Element" : "Elemente"} • ${s}`,
  addedToRunningQueue: (c) =>
    `Zur laufenden Warteschlange hinzugefügt (+${c}) — startet automatisch danach.`,
  addedToQueue: (c) => `Hinzugefügt: ${c} ${c === 1 ? "Element" : "Elemente"}`,
  alreadyInQueue: "Ausgewählte Elemente sind bereits in der Warteschlange.",
  noValidFiles: "Keine gültigen Dateien oder Ordner gefunden.",
  speedLabel: "Tempo (10s)",
  peakLabel: "Spitze",
  savingsLabel: "Gespart",
  windowBadge: "2 Min • Hover",
  stateReady: "Bereit",
  stateCompressing: "Komprimiert",
  stateCancelling: "Abbruch…",
  stateDone: "Abgeschlossen",
  stateCancelled: "Abgebrochen",
  etaLabel: "Restzeit (ETA)",
  elapsedLabel: "Verstrichen",
  rawDataLabel: "Rohdaten",
  savedVolumeLabel: "Gesparter Platz",
  initialFileHint: "Dateien oder Ordner hinzufügen und oben auf Komprimierung starten klicken.",
  startingFile: (n) => `Starte: ${n}…`,
  calculating: "Berechne…",
  chartEmptyHint: "Live 2-Minuten-Diagramm für Tempo & Platzersparnis",
  chartNow: "Jetzt",
  tooltipNow: "Gerade eben",
  tooltipAgoMin: (m, s) => `Vor ${m}m ${s}s`,
  tooltipAgoSec: (s) => `Vor ${s}s`,
  tooltipSpeed: "Tempo:",
  tooltipSavings: "Gespart:",
  settingsTitle: "Komprimierungseinstellungen",
  videoCodecLabel: "Video-Codec",
  detectingEncoders: "Erkenne GPU-Encoder…",
  recommendedTag: "Empfohlen",
  defaultTag: "Standard",
  videoQualityLabel: "Videoqualität",
  qualityHigh: "Hoch (CQP 22)",
  qualityBalanced: "Ausgewogen (CQP 26)",
  qualityCompact: "Sparsam (CQP 30)",
  gpuConcurrencyLabel: "Parallele GPU-Videos",
  concurrencyAuto: "Auto (Dynamisch 2–4)",
  concurrency2: "2 Videos gleichzeitig (Empfohlen)",
  concurrency3: "3 Videos gleichzeitig",
  concurrency4: "4 Videos gleichzeitig",
  concurrency1: "1 Video (Sequenziell)",
  dataLevelLabel: "Datenkomprimierung (.zst)",
  levelFast: "Schnell (-3)",
  levelBalanced: "Ausgewogen (-10)",
  levelUltra: "Ultra (-19)",
  cpuThreadsLabel: "CPU-Threads",
  threadsFormat: (n) => `${n} ${n === 1 ? "Thread" : "Threads"}`,
  targetDirLabel: "Zielordner",
  targetDirMuted: "(leer lassen für gleichen Ordner)",
  browseTargetBtn: "Ordner wählen",
  languageLabel: "Sprache",
  languageAuto: (d) => `Auto (System: ${d})`,
  togglePackTitle: "Videos als Archiv bündeln (.tar.zst)",
  togglePackDesc: "Am Ende alles in eine Datei packen",
  toggleAutoCancelTitle: "Smart-Überspringen (< 5 %)",
  toggleAutoCancelDesc: "Ausgabe verwerfen bei geringer Ersparnis",
  toggleBgTitle: "Hintergrundpriorität",
  toggleBgDesc: "Schont Ressourcen, damit der PC beim Arbeiten oder Spielen flüssig bleibt",
  toggleDeleteTitle: "Original löschen",
  toggleDeleteDesc: "Quelle nach erfolgreicher Komprimierung löschen",
  priorityBgMsg: "Priorität live auf Hintergrund (Below Normal) umgestellt.",
  priorityNormalMsg: "Priorität live auf Normal (volle Leistung) umgestellt.",
  queueFinishedMsg: (c) => `Warteschlange fertig! Verarbeitet: ${c}.`,
  cancelledMsg: "Komprimierung abgebrochen und temporäre Dateien bereinigt.",
};

const pl: Translations = {
  ...en,
  detectingGpu: "Wykrywanie GPU…",
  gpuCpuOnly: "Tylko CPU",
  ffmpegMissingPill: "Brak FFmpeg",
  startBtn: "Rozpocznij kompresję",
  compressingBtn: "Kompresja…",
  cancellingBtn: "Anulowanie…",
  cancelBtn: "Anuluj",
  ffmpegBannerTitle: "Nie znaleziono FFmpeg",
  ffmpegBannerDesc:
    "FFmpeg jest wymagany do kompresji wideo GPU. Kliknij, aby pobrać i zainstalować automatycznie (~90 MB, bez uprawnień admina).",
  installFfmpegBtn: "Zainstaluj FFmpeg automatycznie",
  installingFfmpegBtn: "Instalowanie FFmpeg…",
  dropTitle: "Przeciągnij i upuść pliki lub foldery tutaj",
  dropHint: "Wideo, dokumenty lub całe foldery — możesz dodawać także w trakcie pracy",
  browseFiles: "Pliki",
  browseFolders: "Foldery",
  queueTitle: "Kolejka kompresji",
  clearDone: "Wyczyść gotowe",
  clearAll: "Wyczyść wszystko",
  emptyQueue: "Nie wybrano jeszcze żadnych plików ani folderów.",
  doneSection: (c) => `Gotowe (${c})`,
  badgeRunning: "W trakcie…",
  badgeDone: (sav, dur) => `Gotowe • ${sav} • ${dur}`,
  badgeError: "Błąd",
  badgeFolder: "Folder",
  badgeVideoFolder: (c) => `Folder wideo (${c}× GPU)`,
  badgeUncompressed: "Nieskompresowane dane",
  badgeAlreadyCompressed: "Skompresowane archiwum",
  queueSummary: (c, s) => `${c} poz. • ${s}`,
  speedLabel: "Prędkość (10s)",
  peakLabel: "Szczyt",
  savingsLabel: "Zaoszczędzono",
  windowBadge: "2 min • najedź",
  stateReady: "Gotowy",
  stateCompressing: "Kompresja",
  stateCancelling: "Anulowanie…",
  stateDone: "Zakończono",
  stateCancelled: "Anulowano",
  etaLabel: "Pozostały czas (ETA)",
  elapsedLabel: "Czas trwania",
  rawDataLabel: "Dane surowe",
  savedVolumeLabel: "Zaoszczędzone miejsce",
  calculating: "Obliczanie…",
  chartEmptyHint: "Wykres prędkości i oszczędności miejsca (2 min)",
  chartNow: "Teraz",
  tooltipNow: "Teraz",
  tooltipAgoMin: (m, s) => `${m}m ${s}s temu`,
  tooltipAgoSec: (s) => `${s}s temu`,
  tooltipSpeed: "Prędkość:",
  tooltipSavings: "Oszczędność:",
  settingsTitle: "Ustawienia kompresji",
  videoCodecLabel: "Kodek wideo",
  recommendedTag: "Zalecane",
  defaultTag: "Domyślne",
  videoQualityLabel: "Jakość wideo",
  qualityHigh: "Wysoka (CQP 22)",
  qualityBalanced: "Zrównoważona (CQP 26)",
  qualityCompact: "Oszczędna (CQP 30)",
  gpuConcurrencyLabel: "Równoległe wideo GPU",
  concurrencyAuto: "Auto (Dynamicznie 2–4)",
  concurrency2: "2 wideo naraz (Zalecane)",
  concurrency3: "3 wideo naraz",
  concurrency4: "4 wideo naraz",
  concurrency1: "1 wideo (Sekwencyjnie)",
  dataLevelLabel: "Poziom kompresji danych (.zst)",
  levelFast: "Szybka (-3)",
  levelBalanced: "Zrównoważona (-10)",
  levelUltra: "Ultra (-19)",
  cpuThreadsLabel: "Wątki CPU",
  threadsFormat: (n) => `${n} ${n === 1 ? "wątek" : "wątków"}`,
  targetDirLabel: "Folder docelowy",
  targetDirMuted: "(zostaw puste, aby zapisać obok oryginału)",
  browseTargetBtn: "Wybierz folder",
  languageLabel: "Język",
  languageAuto: (d) => `Auto (System: ${d})`,
  togglePackTitle: "Spakuj wideo do archiwum (.tar.zst)",
  togglePackDesc: "Połącz wszystko w jeden plik na końcu",
  toggleAutoCancelTitle: "Inteligentne pomijanie (< 5%)",
  toggleAutoCancelDesc: "Odrzuć wynik przy małej oszczędności",
  toggleBgTitle: "Priorytet w tle",
  toggleBgDesc: "Oszczędza zasoby, aby komputer działał płynnie podczas pracy lub grania",
  toggleDeleteTitle: "Usuń oryginał",
  toggleDeleteDesc: "Usuń źródło po udanej kompresji",
  priorityBgMsg: "Priorytet przełączony w tle (Below Normal).",
  priorityNormalMsg: "Priorytet przełączony na Normalny.",
  queueFinishedMsg: (c) => `Kolejka zakończona! Przetworzono: ${c}.`,
  cancelledMsg: "Kompresja anulowana, pliki tymczasowe usunięte.",
};

const fr: Translations = {
  ...en,
  detectingGpu: "Détection GPU…",
  gpuCpuOnly: "CPU uniquement",
  ffmpegMissingPill: "FFmpeg manquant",
  startBtn: "Démarrer",
  compressingBtn: "Compression…",
  cancellingBtn: "Annulation…",
  cancelBtn: "Annuler",
  ffmpegBannerTitle: "FFmpeg introuvable",
  ffmpegBannerDesc:
    "FFmpeg est requis pour la compression vidéo GPU. Cliquez pour le télécharger et l'installer automatiquement (~90 Mo, sans droits admin).",
  installFfmpegBtn: "Installer FFmpeg automatiquement",
  installingFfmpegBtn: "Installation…",
  dropTitle: "Glissez-déposez des fichiers ou dossiers ici",
  dropHint: "Vidéos, documents ou dossiers entiers — ajout possible pendant l'exécution",
  browseFiles: "Fichiers",
  browseFolders: "Dossiers",
  queueTitle: "File de compression",
  clearDone: "Effacer terminés",
  clearAll: "Tout effacer",
  emptyQueue: "Aucun fichier ni dossier sélectionné.",
  doneSection: (c) => `Terminé (${c})`,
  badgeRunning: "En cours…",
  badgeDone: (sav, dur) => `Terminé • ${sav} • ${dur}`,
  badgeError: "Erreur",
  badgeFolder: "Dossier",
  badgeVideoFolder: (c) => `Dossier vidéo (${c}× GPU)`,
  badgeUncompressed: "Données non compressées",
  badgeAlreadyCompressed: "Archive compressée",
  speedLabel: "Vitesse (10s)",
  peakLabel: "Pic",
  savingsLabel: "Espace gagné",
  windowBadge: "2 min • survol",
  stateReady: "Prêt",
  stateCompressing: "Compression",
  stateCancelling: "Annulation…",
  stateDone: "Terminé",
  stateCancelled: "Annulé",
  etaLabel: "Temps restant (ETA)",
  elapsedLabel: "Temps écoulé",
  rawDataLabel: "Données brutes",
  savedVolumeLabel: "Volume économisé",
  calculating: "Calcul…",
  chartEmptyHint: "Graphique en direct sur 2 minutes",
  chartNow: "Maint.",
  tooltipNow: "À l'instant",
  tooltipAgoMin: (m, s) => `Il y a ${m}m ${s}s`,
  tooltipAgoSec: (s) => `Il y a ${s}s`,
  tooltipSpeed: "Vitesse :",
  tooltipSavings: "Gain :",
  settingsTitle: "Paramètres de compression",
  videoCodecLabel: "Codec vidéo",
  recommendedTag: "Recommandé",
  defaultTag: "Par défaut",
  videoQualityLabel: "Qualité vidéo",
  qualityHigh: "Haute (CQP 22)",
  qualityBalanced: "Équilibrée (CQP 26)",
  qualityCompact: "Compacte (CQP 30)",
  gpuConcurrencyLabel: "Vidéos GPU en parallèle",
  concurrencyAuto: "Auto (Dynamique 2–4)",
  concurrency2: "2 vidéos à la fois (Recommandé)",
  concurrency3: "3 vidéos à la fois",
  concurrency4: "4 vidéos à la fois",
  concurrency1: "1 vidéo (Séquentiel)",
  dataLevelLabel: "Niveau de compression (.zst)",
  levelFast: "Rapide (-3)",
  levelBalanced: "Équilibré (-10)",
  levelUltra: "Ultra (-19)",
  cpuThreadsLabel: "Threads CPU",
  targetDirLabel: "Dossier de destination",
  targetDirMuted: "(vide = à côté de l'original)",
  browseTargetBtn: "Choisir",
  languageLabel: "Langue",
  languageAuto: (d) => `Auto (Système : ${d})`,
  togglePackTitle: "Empaqueter les vidéos (.tar.zst)",
  togglePackDesc: "Tout regrouper en un seul fichier à la fin",
  toggleAutoCancelTitle: "Ignorer si gain < 5 %",
  toggleAutoCancelDesc: "Rejeter la sortie si l'économie est faible",
  toggleBgTitle: "Priorité en arrière-plan",
  toggleBgDesc: "Limite l'usage pour garder le PC fluide pendant le travail ou le jeu",
  toggleDeleteTitle: "Supprimer l'original",
  toggleDeleteDesc: "Supprimer la source après réussite",
  queueFinishedMsg: (c) => `File terminée ! Traités : ${c}.`,
  cancelledMsg: "Compression annulée et fichiers temporaires supprimés.",
};

const es: Translations = {
  ...en,
  detectingGpu: "Detectando GPU…",
  gpuCpuOnly: "Solo CPU",
  ffmpegMissingPill: "Falta FFmpeg",
  startBtn: "Iniciar compresión",
  compressingBtn: "Comprimiendo…",
  cancellingBtn: "Cancelando…",
  cancelBtn: "Cancelar",
  ffmpegBannerTitle: "FFmpeg no encontrado",
  ffmpegBannerDesc:
    "FFmpeg es necesario para comprimir vídeo por GPU. Haz clic para descargarlo e instalarlo automáticamente (~90 MB, sin admin).",
  installFfmpegBtn: "Instalar FFmpeg automáticamente",
  installingFfmpegBtn: "Instalando…",
  dropTitle: "Arrastra y suelta archivos o carpetas aquí",
  dropHint: "Vídeos, documentos o carpetas — puedes añadir más mientras se ejecuta",
  browseFiles: "Archivos",
  browseFolders: "Carpetas",
  queueTitle: "Cola de compresión",
  clearDone: "Limpiar listos",
  clearAll: "Limpiar todo",
  emptyQueue: "Aún no hay archivos ni carpetas seleccionados.",
  doneSection: (c) => `Listo (${c})`,
  badgeRunning: "En curso…",
  badgeDone: (sav, dur) => `Listo • ${sav} • ${dur}`,
  badgeFolder: "Carpeta",
  badgeVideoFolder: (c) => `Carpeta de vídeo (${c}× GPU)`,
  speedLabel: "Velocidad (10s)",
  peakLabel: "Pico",
  savingsLabel: "Espacio ahorrado",
  windowBadge: "2 min • pasar ratón",
  stateReady: "Listo",
  stateCompressing: "Comprimiendo",
  stateDone: "Completado",
  stateCancelled: "Cancelado",
  etaLabel: "Tiempo restante (ETA)",
  elapsedLabel: "Transcurrido",
  rawDataLabel: "Datos brutos",
  savedVolumeLabel: "Espacio ahorrado",
  calculating: "Calculando…",
  chartNow: "Ahora",
  tooltipNow: "Ahora mismo",
  tooltipAgoMin: (m, s) => `Hace ${m}m ${s}s`,
  tooltipAgoSec: (s) => `Hace ${s}s`,
  tooltipSpeed: "Velocidad:",
  tooltipSavings: "Ahorro:",
  settingsTitle: "Ajustes de compresión",
  videoCodecLabel: "Códec de vídeo",
  recommendedTag: "Recomendado",
  videoQualityLabel: "Calidad de vídeo",
  qualityHigh: "Alta (CQP 22)",
  qualityBalanced: "Equilibrada (CQP 26)",
  qualityCompact: "Compacta (CQP 30)",
  gpuConcurrencyLabel: "Vídeos GPU en paralelo",
  concurrencyAuto: "Auto (Dinámico 2–4)",
  concurrency2: "2 vídeos a la vez (Recomendado)",
  concurrency3: "3 vídeos a la vez",
  concurrency4: "4 vídeos a la vez",
  concurrency1: "1 vídeo (Secuencial)",
  dataLevelLabel: "Nivel de compresión (.zst)",
  levelFast: "Rápida (-3)",
  levelBalanced: "Equilibrada (-10)",
  cpuThreadsLabel: "Hilos de CPU",
  threadsFormat: (n) => `${n} ${n === 1 ? "hilo" : "hilos"}`,
  targetDirLabel: "Carpeta de destino",
  targetDirMuted: "(vacío = junto al original)",
  browseTargetBtn: "Elegir",
  languageLabel: "Idioma",
  languageAuto: (d) => `Auto (Sistema: ${d})`,
  togglePackTitle: "Empaquetar vídeos (.tar.zst)",
  togglePackDesc: "Unir todo en un solo archivo al final",
  toggleAutoCancelTitle: "Omitir inteligente (< 5%)",
  toggleAutoCancelDesc: "Descartar si el ahorro es mínimo",
  toggleBgTitle: "Prioridad en segundo plano",
  toggleBgDesc: "Usa menos recursos para que el PC siga fluido al trabajar o jugar",
  toggleDeleteTitle: "Eliminar original",
  toggleDeleteDesc: "Borrar origen tras completar",
  queueFinishedMsg: (c) => `¡Cola finalizada! Procesados: ${c}.`,
  cancelledMsg: "Compresión cancelada y archivos temporales eliminados.",
};

const it: Translations = {
  ...en,
  detectingGpu: "Rilevamento GPU…",
  gpuCpuOnly: "Solo CPU",
  ffmpegMissingPill: "FFmpeg mancante",
  startBtn: "Avvia compressione",
  compressingBtn: "Compressione…",
  cancellingBtn: "Annullamento…",
  cancelBtn: "Annulla",
  ffmpegBannerTitle: "FFmpeg non trovato",
  ffmpegBannerDesc:
    "FFmpeg è necessario per la compressione video GPU. Clicca per scaricarlo e installarlo automaticamente (~90 MB).",
  installFfmpegBtn: "Installa FFmpeg automaticamente",
  dropTitle: "Trascina file o cartelle qui",
  dropHint: "Video, documenti o cartelle intere — aggiungibili anche durante l'esecuzione",
  browseFiles: "File",
  browseFolders: "Cartelle",
  queueTitle: "Coda di compressione",
  clearDone: "Pulisci completati",
  clearAll: "Pulisci tutto",
  emptyQueue: "Nessun file o cartella selezionata.",
  doneSection: (c) => `Completati (${c})`,
  badgeRunning: "In corso…",
  badgeDone: (sav, dur) => `Fatto • ${sav} • ${dur}`,
  badgeFolder: "Cartella",
  badgeVideoFolder: (c) => `Cartella video (${c}× GPU)`,
  speedLabel: "Velocità (10s)",
  peakLabel: "Picco",
  savingsLabel: "Spazio risparmiato",
  stateReady: "Pronto",
  stateCompressing: "Compressione",
  stateDone: "Completato",
  stateCancelled: "Annullato",
  etaLabel: "Tempo rimanente (ETA)",
  elapsedLabel: "Trascorso",
  rawDataLabel: "Dati grezzi",
  savedVolumeLabel: "Spazio risparmiato",
  calculating: "Calcolo…",
  chartNow: "Ora",
  tooltipNow: "Adesso",
  tooltipAgoMin: (m, s) => `${m}m ${s}s fa`,
  tooltipAgoSec: (s) => `${s}s fa`,
  settingsTitle: "Impostazioni di compressione",
  videoCodecLabel: "Codec video",
  recommendedTag: "Consigliato",
  videoQualityLabel: "Qualità video",
  qualityHigh: "Alta (CQP 22)",
  qualityBalanced: "Bilanciata (CQP 26)",
  qualityCompact: "Compatta (CQP 30)",
  gpuConcurrencyLabel: "Video GPU in parallelo",
  concurrencyAuto: "Auto (Dinamico 2–4)",
  concurrency2: "2 video insieme (Consigliato)",
  dataLevelLabel: "Compressione dati (.zst)",
  levelFast: "Veloce (-3)",
  levelBalanced: "Bilanciata (-10)",
  cpuThreadsLabel: "Thread CPU",
  targetDirLabel: "Cartella di destinazione",
  targetDirMuted: "(vuoto = accanto all'originale)",
  browseTargetBtn: "Scegli",
  languageLabel: "Lingua",
  languageAuto: (d) => `Auto (Sistema: ${d})`,
  togglePackTitle: "Archivia video insieme (.tar.zst)",
  togglePackDesc: "Unisci tutto in un unico file alla fine",
  toggleAutoCancelTitle: "Salta intelligente (< 5%)",
  toggleAutoCancelDesc: "Scarta se il risparmio è minimo",
  toggleBgTitle: "Priorità in background",
  toggleBgDesc: "Usa meno risorse così il PC resta fluido mentre lavori o giochi",
  toggleDeleteTitle: "Elimina originale",
  toggleDeleteDesc: "Rimuovi sorgente dopo il completamento",
};

const nl: Translations = {
  ...en,
  detectingGpu: "GPU detecteren…",
  gpuCpuOnly: "Alleen CPU",
  ffmpegMissingPill: "FFmpeg ontbreekt",
  startBtn: "Start compressie",
  compressingBtn: "Comprimeren…",
  cancelBtn: "Annuleren",
  ffmpegBannerTitle: "FFmpeg niet gevonden",
  installFfmpegBtn: "FFmpeg automatisch installeren",
  dropTitle: "Sleep bestanden of mappen hierheen",
  browseFiles: "Bestanden",
  browseFolders: "Mappen",
  queueTitle: "Compressiewachtrij",
  clearDone: "Voltooide wissen",
  clearAll: "Alles wissen",
  emptyQueue: "Nog geen bestanden of mappen geselecteerd.",
  doneSection: (c) => `Klaar (${c})`,
  badgeRunning: "Bezig…",
  badgeDone: (sav, dur) => `Klaar • ${sav} • ${dur}`,
  badgeFolder: "Map",
  badgeVideoFolder: (c) => `Videomap (${c}× GPU)`,
  speedLabel: "Snelheid (10s)",
  peakLabel: "Piek",
  savingsLabel: "Bespaard",
  stateReady: "Klaar",
  stateCompressing: "Bezig",
  stateDone: "Voltooid",
  stateCancelled: "Geannuleerd",
  etaLabel: "Resterende tijd (ETA)",
  elapsedLabel: "Verstreken",
  savedVolumeLabel: "Bespaarde ruimte",
  chartNow: "Nu",
  tooltipNow: "Nu",
  settingsTitle: "Compressie-instellingen",
  videoCodecLabel: "Videocodec",
  recommendedTag: "Aanbevolen",
  videoQualityLabel: "Videokwaliteit",
  targetDirLabel: "Doelmap",
  browseTargetBtn: "Map kiezen",
  languageLabel: "Taal",
  languageAuto: (d) => `Auto (Systeem: ${d})`,
  togglePackTitle: "Video's bundelen (.tar.zst)",
  toggleBgTitle: "Achtergrondprioriteit",
  toggleDeleteTitle: "Origineel verwijderen",
};

const pt: Translations = {
  ...en,
  detectingGpu: "Detetando GPU…",
  gpuCpuOnly: "Apenas CPU",
  ffmpegMissingPill: "FFmpeg em falta",
  startBtn: "Iniciar compressão",
  compressingBtn: "A comprimir…",
  cancelBtn: "Cancelar",
  ffmpegBannerTitle: "FFmpeg não encontrado",
  installFfmpegBtn: "Instalar FFmpeg automaticamente",
  dropTitle: "Arraste e solte ficheiros ou pastas aqui",
  browseFiles: "Ficheiros",
  browseFolders: "Pastas",
  queueTitle: "Fila de compressão",
  clearDone: "Limpar concluídos",
  clearAll: "Limpar tudo",
  emptyQueue: "Nenhum ficheiro ou pasta selecionado.",
  doneSection: (c) => `Concluído (${c})`,
  badgeRunning: "Em curso…",
  badgeDone: (sav, dur) => `Concluído • ${sav} • ${dur}`,
  badgeFolder: "Pasta",
  badgeVideoFolder: (c) => `Pasta de vídeo (${c}× GPU)`,
  speedLabel: "Velocidade (10s)",
  peakLabel: "Pico",
  savingsLabel: "Espaço poupado",
  stateReady: "Pronto",
  stateCompressing: "A comprimir",
  stateDone: "Concluído",
  stateCancelled: "Cancelado",
  etaLabel: "Tempo restante (ETA)",
  elapsedLabel: "Decorrido",
  savedVolumeLabel: "Espaço poupado",
  chartNow: "Agora",
  tooltipNow: "Agora",
  settingsTitle: "Definições de compressão",
  videoCodecLabel: "Codec de vídeo",
  recommendedTag: "Recomendado",
  videoQualityLabel: "Qualidade de vídeo",
  targetDirLabel: "Pasta de destino",
  browseTargetBtn: "Escolher",
  languageLabel: "Idioma",
  languageAuto: (d) => `Auto (Sistema: ${d})`,
  togglePackTitle: "Empacotar vídeos (.tar.zst)",
  toggleBgTitle: "Prioridade em segundo plano",
  toggleDeleteTitle: "Apagar original",
};

const uk: Translations = {
  ...en,
  detectingGpu: "Визначення GPU…",
  gpuCpuOnly: "Лише CPU",
  ffmpegMissingPill: "Немає FFmpeg",
  startBtn: "Почати стиснення",
  compressingBtn: "Стиснення…",
  cancellingBtn: "Скасування…",
  cancelBtn: "Скасувати",
  ffmpegBannerTitle: "FFmpeg не знайдено",
  ffmpegBannerDesc:
    "Для GPU-стиснення відео потрібен FFmpeg. Натисніть, щоб автоматично завантажити та встановити (~90 МБ, без прав адміністратора).",
  installFfmpegBtn: "Встановити FFmpeg автоматично",
  installingFfmpegBtn: "Встановлення…",
  dropTitle: "Перетягніть файли або папки сюди",
  dropHint: "Відео, документи або цілі папки — можна додавати навіть під час роботи",
  browseFiles: "Файли",
  browseFolders: "Папки",
  queueTitle: "Черга стиснення",
  clearDone: "Очистити готові",
  clearAll: "Очистити все",
  emptyQueue: "Файли або папки ще не вибрано.",
  doneSection: (c) => `Готово (${c})`,
  badgeRunning: "Виконується…",
  badgeDone: (sav, dur) => `Готово • ${sav} • ${dur}`,
  badgeError: "Помилка",
  badgeFolder: "Папка",
  badgeVideoFolder: (c) => `Папка відео (${c}× GPU)`,
  speedLabel: "Швидкість (10с)",
  peakLabel: "Пік",
  savingsLabel: "Зекономлено",
  stateReady: "Готово",
  stateCompressing: "Стиснення",
  stateDone: "Завершено",
  stateCancelled: "Скасовано",
  etaLabel: "Залишилось (ETA)",
  elapsedLabel: "Минуло",
  rawDataLabel: "Оброблено",
  savedVolumeLabel: "Зекономлений обсяг",
  calculating: "Розрахунок…",
  chartNow: "Зараз",
  tooltipNow: "Щойно",
  settingsTitle: "Налаштування стиснення",
  videoCodecLabel: "Відеокодек",
  recommendedTag: "Рекомендовано",
  videoQualityLabel: "Якість відео",
  targetDirLabel: "Папка призначення",
  browseTargetBtn: "Вибрати",
  languageLabel: "Мова",
  languageAuto: (d) => `Авто (Система: ${d})`,
  togglePackTitle: "Запакувати відео в архів (.tar.zst)",
  toggleBgTitle: "Фоновий пріоритет",
  toggleDeleteTitle: "Видалити оригінал",
};

const hu: Translations = {
  ...en,
  detectingGpu: "GPU felismerése…",
  gpuCpuOnly: "Csak CPU",
  ffmpegMissingPill: "FFmpeg hiányzik",
  startBtn: "Tömörítés indítása",
  compressingBtn: "Tömörítés…",
  cancellingBtn: "Megszakítás…",
  cancelBtn: "Mégse",
  ffmpegBannerTitle: "FFmpeg nem található",
  installFfmpegBtn: "FFmpeg automatikus telepítése",
  dropTitle: "Húzd ide a fájlokat vagy mappákat",
  browseFiles: "Fájlok",
  browseFolders: "Mappák",
  queueTitle: "Tömörítési sor",
  clearDone: "Készek törlése",
  clearAll: "Összes törlése",
  emptyQueue: "Még nincs kiválasztott fájl vagy mappa.",
  doneSection: (c) => `Kész (${c})`,
  badgeRunning: "Folyamatban…",
  badgeDone: (sav, dur) => `Kész • ${sav} • ${dur}`,
  badgeError: "Hiba",
  badgeFolder: "Mappa",
  badgeVideoFolder: (c) => `Videó mappa (${c}× GPU)`,
  speedLabel: "Sebesség (10s)",
  peakLabel: "Csúcs",
  savingsLabel: "Megtakarítás",
  stateReady: "Kész",
  stateCompressing: "Tömörítés",
  stateDone: "Befejezve",
  stateCancelled: "Megszakítva",
  etaLabel: "Hátralévő idő (ETA)",
  elapsedLabel: "Eltelt idő",
  savedVolumeLabel: "Megtakarított hely",
  chartNow: "Most",
  tooltipNow: "Most",
  settingsTitle: "Tömörítési beállítások",
  videoCodecLabel: "Videó kodek",
  recommendedTag: "Ajánlott",
  videoQualityLabel: "Videó minőség",
  targetDirLabel: "Célmappa",
  browseTargetBtn: "Mappa",
  languageLabel: "Nyelv",
  languageAuto: (d) => `Auto (Rendszer: ${d})`,
  togglePackTitle: "Videók archiválása (.tar.zst)",
  toggleBgTitle: "Háttér prioritás",
  toggleDeleteTitle: "Eredeti törlése",
};

const DICTS: Record<LangCode, Translations> = {
  en,
  cs,
  sk,
  de,
  pl,
  fr,
  es,
  it,
  nl,
  pt,
  uk,
  hu,
};

const STORAGE_KEY = "smartcompressor_lang";

export function detectSystemLanguage(): LangCode {
  const candidates =
    Array.isArray(navigator.languages) && navigator.languages.length > 0
      ? navigator.languages
      : [navigator.language || "en"];

  for (const raw of candidates) {
    const base = raw.toLowerCase().split(/[-_]/)[0] as LangCode;
    if (base in DICTS) {
      return base;
    }
  }
  return "en";
}

export function getSavedLanguageSetting(): "auto" | LangCode {
  const saved = window.localStorage.getItem(STORAGE_KEY);
  if (saved && saved in DICTS) {
    return saved as LangCode;
  }
  return "auto";
}

export function setLanguageSetting(value: "auto" | LangCode): LangCode {
  if (value === "auto") {
    window.localStorage.removeItem(STORAGE_KEY);
    return detectSystemLanguage();
  }
  window.localStorage.setItem(STORAGE_KEY, value);
  return value;
}

export function getActiveLanguage(): LangCode {
  const setting = getSavedLanguageSetting();
  return setting === "auto" ? detectSystemLanguage() : setting;
}

export function getLangNativeName(code: LangCode): string {
  return SUPPORTED_LANGUAGES.find((l) => l.code === code)?.nativeName || "English";
}

export function t(): Translations {
  return DICTS[getActiveLanguage()];
}
