# Contributing to SmartCompressor

Contributions, bug reports, translations, and especially **NVIDIA NVENC** and **Intel QSV** hardware testing feedback are very welcome!

## Development Setup

1. Install [Node.js 18+](https://nodejs.org/) and [Rust](https://rustup.rs/) (with Windows MSVC Build Tools).
2. Clone the repository and install dependencies:
   ```bash
   git clone https://github.com/chromczyt/SmartCompressor.git
   cd SmartCompressor
   npm install
   ```
3. Run the app in development mode:
   ```bash
   npm run tauri dev
   ```

## Before Opening a Pull Request

- Keep changes focused and clean.
- Verify both frontend and Rust backend compile with zero errors/warnings:
  ```bash
  npm run build
  cargo check --manifest-path src-tauri/Cargo.toml
  ```
- If you add or adjust UI text, update `src/i18n.ts` (at minimum `en`).
- Never commit personal paths, sample media files, or build artifacts.

## Hardware Testing Help

SmartCompressor v1.0 was primarily tested on AMD Radeon (AMF) hardware. If you test on **NVIDIA (NVENC)** or **Intel (QSV)** and notice suboptimal flags, fallback triggers, or speed improvements, please open an issue or PR with your GPU model and FFmpeg output!
