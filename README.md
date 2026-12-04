# SmartCompressor

A fast, modern desktop video & archive compressor for Windows built with **Rust + Tauri v2**, featuring automatic GPU detection (AMD AMF, NVIDIA NVENC, Intel QSV), multithreaded Zstd archiving, built-in `.tar.zst` decompression, and a live 2-minute Steam-style telemetry graph.

## Key Features

- **Smart Content Detection & Unified Workflow**
  - Video files and video folders (`.mp4`, `.mov`, `.mkv`, `.avi`, `.webm`, …) are automatically routed to hardware-accelerated **GPU FFmpeg** and optionally bundled into a single `.tar.zst` archive at the end (preserving subfolders and sidecar files).
  - General data/game folders and files are compressed with multithreaded **Zstd** (`.tar.zst` / `.zst`).
  - Drop any `.tar.zst` or `.zst` file into the queue to **extract it directly inside the app** (with Zip-Slip / path-traversal protection).
- **Automatic GPU Detection & Parallel GPU Pool**
  - Automatically probes working hardware encoders on your system at startup and picks the best codec (`AV1 → HEVC → H.264 → CPU x265`).
  - Supports **parallel GPU video encoding (1–4 streams)** as well as an **Auto (Dynamic 2–4)** mode that measures combined throughput in real time.
- **Built-in FFmpeg Checker & 1-Click Auto-Install**
  - Detects `ffmpeg` / `ffprobe` in `PATH` or locally. If missing, a single click downloads and installs FFmpeg Essentials into `%LOCALAPPDATA%\SmartCompressor\ffmpeg` — **no admin rights required**.
- **Steam-Style 2-Minute Live Telemetry**
  - Smooth 10-second rolling throughput average (`MB/s` + peak), space-saved percentage (`%` + `GB`), ETA, elapsed time, raw data counters, and interactive hover scrubbing across a 2-minute history graph.
- **Safe & User-Friendly**
  - **Atomic `.part` writes:** Never leaves half-written corrupted archives or truncated videos if cancelled or closed.
  - **Instant Cancel:** Cleanly terminates all active `ffmpeg` child processes and removes temporary files.
  - **Dynamic Background Priority:** Toggle *Below Normal* priority anytime (even mid-compression) to keep your PC smooth while gaming or working.
  - **Pre-flight Safety Guards:** Checks destination drive free space before starting and asks for confirmation when *Delete original* is enabled.
  - **12 European Languages (Auto-Detected):** Automatically adapts to your Windows language (`EN, CS, SK, DE, PL, FR, ES, IT, NL, PT, UK, HU`) with an optional manual language selector.
  - **GitHub Update Checker:** Quietly checks for newer releases on startup.

## GPU Support Matrix (v1.0.1)

| GPU Vendor | Encoders | Pipeline | Testing Status |
| :--- | :--- | :--- | :--- |
| **AMD Radeon (AMF)** | `av1_amf`, `hevc_amf`, `h264_amf` | Zero-copy D3D11VA (`d3d11`) + CQP | ✅ Thoroughly tested (RDNA 4 / 3840×1080@60 OBS) |
| **NVIDIA GeForce (NVENC)** | `av1_nvenc`, `hevc_nvenc`, `h264_nvenc` | CUDA hardware decode + VBR CQ | ✅ Tested on NVIDIA GTX (single-file test verified; RTX/AV1 feedback welcome) |
| **Intel Arc / iGPU (QSV)** | `av1_qsv`, `hevc_qsv`, `h264_qsv` | QSV hardware decode + Global Quality | 🧪 Implemented — community feedback welcome! |
| **CPU Fallback** | `libx265` | Multithreaded thread pools | ✅ Tested (up to 24+ threads) |

> **Note for NVIDIA & Intel users:** NVIDIA NVENC has been confirmed working on a GTX card (initial single-file test; multi-GPU systems automatically prioritize the discrete GPU over integrated graphics). Both NVIDIA NVENC and Intel QSV pipelines include automatic 3-tier fallbacks, and additional RTX/AV1 or Intel Arc feedback via [GitHub Issues](https://github.com/chromczyt/SmartCompressor/issues) is very welcome!

## Installation (Windows)

1. Download **`SmartCompressor_1.0.1_x64-setup.exe`** from the [Releases](https://github.com/chromczyt/SmartCompressor/releases/latest) page.
2. Run the installer (per-user install, no administrator privileges needed).
3. On first launch, SmartCompressor checks for **FFmpeg**. If you don't have it installed yet, click **Auto-Install FFmpeg** in the top banner.

## Building from Source

Prerequisites:
- [Node.js 18+](https://nodejs.org/)
- [Rust](https://rustup.rs/) with MSVC Build Tools (Windows)

```bash
npm install
npm run tauri dev     # Development mode with hot reload
npm run tauri build   # Builds Windows NSIS installer (.exe)
```

## License

Released under the [MIT License](LICENSE).
