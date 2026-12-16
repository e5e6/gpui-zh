---
title: macOS
description: 设置 Xcode 和 Metal，在 macOS 上构建并运行 GPUI 应用。
---

# macOS

安装 Xcode 以获取 Metal 着色器工具，并为你的 GPUI 应用启用文本渲染。

## 支持的版本 {#supported-versions}

选择可在你的开发机器上运行的 Xcode 版本。GPUI 使用 Metal 渲染。其着色器构建目标为 macOS 12.0（Monterey），但该设置并不确立独立 GPUI 版本的最低 macOS 版本。

## 系统依赖 {#system-dependencies}

[安装 Rust](../installation.md#requirements)，然后设置 Xcode：

1. 安装[完整 Xcode](https://developer.apple.com/xcode/)，打开它，并在提示时安装 macOS 组件。
2. 如果尚未安装命令行工具，请安装它们：

   ```sh
   xcode-select --install
   ```

3. 选择完整 Xcode，而不是独立的 Command Line Tools，然后接受许可协议。如果你将 Xcode 安装在其他位置，请调整路径：

   ```sh
   sudo xcode-select --switch /Applications/Xcode.app/Contents/Developer
   sudo xcodebuild -license accept
   ```

4. 确认 Xcode 能运行 Metal 编译器，并能找到 Metal 库工具：

   ```sh
   xcrun --sdk macosx metal --version
   xcrun --sdk macosx --find metallib
   ```

## `gpui_platform` 特性 {#gpui-platform-features}

在 `gpui_platform` 上启用 `font-kit` 以绘制文本。

## 平台说明 {#platform-notes}

在 `gpui_platform` 上启用 `runtime_shaders`，让着色器在渲染器启动时编译，而不是在构建时使用 `metal` 和 `metallib`。你仍然需要可用的 macOS 构建工具链以及运行时的 Metal。

## 故障排查 {#troubleshooting}

- [构建报告 Metal 或 Xcode 错误](../troubleshooting.md#metal-or-xcode-errors)
- [文本占据空间但不显示](../troubleshooting.md#missing-macos-glyphs)
