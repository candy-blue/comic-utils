# Comic Utils (漫画工具箱)

<div align="center">

<img src="assets/icon.png" width="128" height="128" alt="Comic Utils Logo" />

### 现代化、高性能的漫画与电子书格式转换、归档与图片提取工具

[![Platform](https://img.shields.io/badge/Platform-Windows%2011%20%7C%2010-0078D4?style=flat-square&logo=windows)](https://github.com/candy-blue/comic-utils/releases)
[![Rust](https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-Tauri%20v2%20%7C%20Fluent%20Design-24C8DB?style=flat-square&logo=tauri)](https://tauri.app/)
[![License](https://img.shields.io/badge/License-MIT-green?style=flat-square)](LICENSE)
[![Release](https://img.shields.io/badge/Release-v2.0.2-blue?style=flat-square)](https://github.com/candy-blue/comic-utils/releases)

**[English](README.md)** | **简体中文**

</div>

---

## 📖 项目简介

**Comic Utils (漫画工具箱)** 是一款专为漫画爱好者、数字藏书整理者及电子书读者打造的高性能桌面工具。v2.0 基于 **Tauri v2 + Rust** 彻底重构，采用 **Windows 11 Fluent Design** 设计语言，体积更小、启动更快，提供流畅的纯色界面与深浅色主题，缩放拖动顺滑无卡顿。

---

## ✨ 核心特性

- 🎨 **原生 Windows 11 Fluent 视觉体验**
  - 采用流畅的纯色 Fluent 界面与 **浅色 / 深色 / 跟随系统** 无缝实时换肤，窗口拖动与缩放更顺滑。
  - **可收起 / 展开侧边导航栏**：参考 Win11 `NavigationView` 交互，展开 `248px` / 收起 `52px` 图标模式并自动记忆状态。
  - **极简圆角细滚动条**：自适应深浅主题，视觉清爽轻量。
- 📦 **智能文件夹打包 (Pack Folders)**
  - 支持将图片文件夹一键打包为 `.cbz`、`.zip`、`.pdf`、`.epub`、`.7z`，自然排序并针对已压缩图片使用 `Stored` 免二次压缩。
  - **递归扫描子文件夹**：自动识别多卷父目录中的子目录并分别打包。
  - **实时队列预览**：添加文件夹后异步统计预估归档数、图片总数与总大小。
- 🔄 **全能格式批量互转 (Convert Format)**
  - 支持 `.cbz`、`.zip`、`.rar`、`.cbr`、`.pdf`、`.epub`、`.mobi`、`.7z` 批量互转为 `.cbz`、`.zip`、`.pdf`、`.epub`、`.7z`。
  - 支持嵌套多话压缩包按自然顺序无损转换，并发队列处理大批量文件快速稳定。
- 📂 **无损图片提取 (Extract Images)**
  - 支持从 `.cbz`、`.zip`、`.rar`、`.cbr`、`.pdf`、`.epub`、`.mobi`、`.7z` 中提取原始图片。
  - **3 种提取方式**：**保留子目录结构（默认）**、平铺到同一文件夹、按原顺序连号重命名（`0001...`），并内置路径安全校验。
- 📋 **可视化多任务中心 (Task Center)**
  - 基于 Rust `tokio` + `spawn_blocking` 可配置并发数（1–8），支持**中途暂停 / 继续 / 取消**与进度节流更新。
  - **失败重试**：支持单个失败/已取消任务重试与一键「重试失败」。
  - **输出文件冲突策略**：支持 **自动重命名（追加 `_1`）** / **跳过已存在项** / **覆盖原文件**。
  - **桌面完成通知 & 一键定位**：队列全部处理完成后发送系统通知（可开关），支持在资源管理器中直接定位输出文件/文件夹。
- 🌐 **多语言即时热切换 (i18n)**
  - 支持 **简体中文** 与 **English** 热切换，同步更新界面文案与原生窗口标题。
- 🚀 **版本更新检测**
  - 内置 GitHub Releases 智能检测（含限流重定向回退），发现新版本后一键前往下载页。

---

## 🖼️ 界面预览

<div align="center">

### 首页概览 (浅色模式 & 深色模式)
<img src="docs/images/home_light.png" width="48%" alt="首页 - 浅色模式" />
<img src="docs/images/home_dark.png" width="48%" alt="首页 - 深色模式" />

<br/><br/>

### 文件夹打包与递归选项
<img src="docs/images/pack_page.png" width="80%" alt="文件夹打包页" />

<br/><br/>

### 实时多任务中心
<img src="docs/images/task_page.png" width="80%" alt="多任务中心" />

</div>

---

## 📊 支持格式对照表

| 核心功能 | 输入格式支持 | 输出格式支持 |
| :--- | :--- | :--- |
| **文件夹打包** | 包含图片 (`.jpg`, `.png`, `.webp`, `.gif`, `.bmp`) 的文件夹 | `.cbz`, `.zip`, `.pdf`, `.epub`, `.7z` |
| **格式互转** | `.cbz`, `.zip`, `.rar`, `.cbr`, `.pdf`, `.epub`, `.mobi`, `.7z` | `.cbz`, `.zip`, `.pdf`, `.epub`, `.7z` |
| **提取图片** | `.cbz`, `.zip`, `.rar`, `.cbr`, `.pdf`, `.epub`, `.mobi`, `.7z` | 原始图片文件夹（默认保留子目录结构） |

> **说明**：
> - **RAR / CBR 格式**：解压与转换需系统已安装 **WinRAR（`UnRAR.exe`）** 或 **7-Zip（`7z.exe`）**；受限于专利与压缩许可，不支持生成新 `.rar` 归档。
> - **PDF 提图**：矢量或 JBIG2/JPX 编码的 PDF 需将 `pdfium.dll` 放在程序同目录；缺失时自动回退至内置纯 Rust 解析器。
> - **MOBI 格式**：已逐步淘汰，推荐将 `.mobi` 转换为现代通用的 **`.epub`** 或 **`.cbz`**。

---

## 🚀 快速上手

### 1. 下载使用（推荐普通用户）
1. 前往 GitHub 的 [Releases 最新发布页面](https://github.com/candy-blue/comic-utils/releases) 下载 Windows 安装包（`Comic Utils_*_x64-setup.exe`）或独立版 `ComicUtils.exe`。
2. 双击安装或直接运行即可使用。

### 2. 开发者本地运行与二次开发
前置依赖：**Node.js 22+**、**pnpm**、**Rust（stable）** 与 **WebView2 Runtime**（Windows 11 已自带）：

```bash
# 1. 克隆代码仓库
git clone https://github.com/candy-blue/comic-utils.git
cd comic-utils

# 2. 安装前端依赖
pnpm install

# 3. 启动开发版桌面应用
pnpm tauri dev
```

### 3. 构建 Windows 安装包
执行 Tauri 生产构建命令：

```bash
pnpm tauri build
```

构建完成后，NSIS 安装包将生成在 **`src-tauri/target/release/bundle/nsis/`**，单文件可执行程序位于 **`src-tauri/target/release/ComicUtils.exe`**。

---

## 🤝 贡献与反馈

欢迎提交 Issue 和 Pull Request 来帮助完善 Comic Utils！
- **问题反馈 / 功能建议**：[GitHub Issues](https://github.com/candy-blue/comic-utils/issues)
- **代码仓库**：[https://github.com/candy-blue/comic-utils](https://github.com/candy-blue/comic-utils)

---

## 📄 开源许可证

本项目基于 [MIT License](LICENSE) 开源。
