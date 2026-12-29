# Comic Utils

<div align="center">

<img src="assets/icon.png" width="128" height="128" alt="Comic Utils Logo" />

### Modern, High-Performance Comic & Ebook Format Converter, Archiver & Extraction Tool

[![Platform](https://img.shields.io/badge/Platform-Windows%2011%20%7C%2010-0078D4?style=flat-square&logo=windows)](https://github.com/candy-blue/comic-utils/releases)
[![Rust](https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-Tauri%20v2%20%7C%20Fluent%20Design-24C8DB?style=flat-square&logo=tauri)](https://tauri.app/)
[![License](https://img.shields.io/badge/License-MIT-green?style=flat-square)](LICENSE)
[![Release](https://img.shields.io/badge/Release-v2.0.2-blue?style=flat-square)](https://github.com/candy-blue/comic-utils/releases)

**English** | **[简体中文](README.zh-CN.md)**

</div>

---

## 📖 Overview

**Comic Utils** is a modern, high-performance desktop application designed for comic book enthusiasts, digital manga collectors, and ebook readers. Completely rebuilt in v2.0 with **Tauri v2 + Rust** and **Windows 11 Fluent Design**, it delivers a much smaller footprint, instant startup, a clean solid Fluent interface with smooth window resizing, and light/dark theming.

---

## ✨ Features

- 🎨 **Native Windows 11 Fluent Aesthetics**
  - Clean solid Fluent surface with smooth window resizing and live **Light / Dark / Follow System** switching without restarting.
  - **Collapsible Navigation Sidebar**: Win11 `NavigationView`-style sidebar (`248px` expanded / `52px` compact icon rail) with persisted state.
  - **Sleek Thin Scrollbars**: Adapts cleanly to both light and dark themes.
- 📦 **Smart Folder Packaging**
  - Bundle image folders into `.cbz`, `.zip`, `.pdf`, `.epub`, or `.7z` with natural sorting and `Stored` mode for pre-compressed images.
  - **Recursive Subfolder Scanning**: Automatically scans parent comic folders and packages each image-containing subfolder separately.
  - **Live Queue Preview**: Asynchronously displays estimated archive counts, total image counts, and total size before starting.
- 🔄 **Batch Format Converter**
  - Convert `.cbz`, `.zip`, `.rar`, `.cbr`, `.pdf`, `.epub`, `.mobi`, and `.7z` archives into `.cbz`, `.zip`, `.pdf`, `.epub`, or `.7z`.
  - Handles nested multi-chapter archives cleanly in natural order with configurable concurrency.
- 📂 **Lossless Image Extraction**
  - Extract original images from `.cbz`, `.zip`, `.rar`, `.cbr`, `.pdf`, `.epub`, `.mobi`, or `.7z` archives.
  - **3 Extraction Modes**: **Preserve folder structure (default)**, Flatten into one folder, or Rename sequentially (`0001...`), with Zip-Slip path sanitization.
- 📋 **Interactive Task Center**
  - Powered by Rust `tokio` + `spawn_blocking` with configurable concurrency (1–8), true mid-task **pause / resume / cancel**, and throttled progress updates.
  - **Retry Support**: Retry individual failed/cancelled tasks or click **Retry Failed** to re-queue all failures.
  - **Output Conflict Policy**: Choose between **Auto-rename (`_1`)**, **Skip existing**, or **Overwrite existing**.
  - **Desktop Notifications & Explorer Integration**: Optional system notification when all queued tasks finish, plus one-click reveal in File Explorer.
- 🌐 **Instant Multi-Language Switching (i18n)**
  - Switch live between **English** and **简体中文**, syncing both UI text and the native window title.
- 🚀 **Update Checker**
  - Checks GitHub Releases (with rate-limit fallback) and opens the release page in one click when a newer version is available.

---

## 🖼️ Screenshots

<div align="center">

### Home Interface (Light & Dark Theme)
<img src="docs/images/home_light.png" width="48%" alt="Home - Light Theme" />
<img src="docs/images/home_dark.png" width="48%" alt="Home - Dark Theme" />

<br/><br/>

### Folder Packaging & Recursive Scan Option
<img src="docs/images/pack_page.png" width="80%" alt="Folder Packaging Page" />

<br/><br/>

### Multi-Task Processing Center
<img src="docs/images/task_page.png" width="80%" alt="Task Center" />

</div>

---

## 📊 Supported Formats

| Feature | Supported Input | Supported Output |
| :--- | :--- | :--- |
| **Folder Packaging** | Image directories (`.jpg`, `.png`, `.webp`, `.gif`, `.bmp`) | `.cbz`, `.zip`, `.pdf`, `.epub`, `.7z` |
| **Format Converter** | `.cbz`, `.zip`, `.rar`, `.cbr`, `.pdf`, `.epub`, `.mobi`, `.7z` | `.cbz`, `.zip`, `.pdf`, `.epub`, `.7z` |
| **Extract Images** | `.cbz`, `.zip`, `.rar`, `.cbr`, `.pdf`, `.epub`, `.mobi`, `.7z` | Folder of extracted images (preserves subfolders by default) |

> **Notes**:
> - **RAR / CBR Format**: Extraction and conversion from RAR/CBR require **WinRAR (`UnRAR.exe`)** or **7-Zip (`7z.exe`)** installed on the system. Creating new RAR archives is restricted by proprietary format licensing.
> - **PDF Extraction**: For vector or JBIG2/JPX PDFs, place `pdfium.dll` next to the executable; otherwise the built-in pure-Rust extractor is used automatically.
> - **MOBI Format**: Deprecated format; converting `.mobi` files to modern **`.epub`** or **`.cbz`** is recommended.

---

## 🚀 Getting Started

### 1. Direct Download (End Users)
1. Download the Windows installer (`Comic Utils_*_x64-setup.exe`) or standalone `ComicUtils.exe` from [GitHub Releases](https://github.com/candy-blue/comic-utils/releases).
2. Run the installer or launch `ComicUtils.exe` directly.

### 2. Run from Source (Developers)
Prerequisites: **Node.js 22+**, **pnpm**, **Rust (stable)**, and **WebView2 Runtime** (preinstalled on Windows 11):

```bash
# 1. Clone the repository
git clone https://github.com/candy-blue/comic-utils.git
cd comic-utils

# 2. Install frontend dependencies
pnpm install

# 3. Launch development app
pnpm tauri dev
```

### 3. Build Windows Installer
Run the Tauri production build command:

```bash
pnpm tauri build
```

The NSIS installer will be placed in **`src-tauri/target/release/bundle/nsis/`**, and the standalone executable at **`src-tauri/target/release/ComicUtils.exe`**.

---

## 🤝 Contributing & Feedback

Contributions, issues, and feature requests are welcome!
- **Submit Feedback / Report Bugs**: [GitHub Issues](https://github.com/candy-blue/comic-utils/issues)
- **Repository**: [https://github.com/candy-blue/comic-utils](https://github.com/candy-blue/comic-utils)

---

## 📄 License

This project is licensed under the [MIT License](LICENSE).
