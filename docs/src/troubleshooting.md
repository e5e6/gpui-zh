---
title: 故障排查
description: 修复常见的 GPUI 构建、窗口和文本渲染问题。
---

# 故障排查

## 文本占据空间但在 macOS 上不显示 {#missing-macos-glyphs}

在 `Cargo.toml` 中为 `gpui_platform` 启用 `font-kit`，然后重新运行应用。未启用时，回退的文本系统会布局文本，但不会绘制字形。

## Linux 上没有窗口出现 {#no-linux-window}

1. 为你的桌面会话启用对应的 [`gpui_platform` 特性](./platforms/linux.md#gpui-platform-features)。
2. 安装该后端所需的 [Linux 系统包](./platforms/linux.md#system-dependencies)。
3. 在桌面会话的终端中重新运行应用。Wayland 请检查 `WAYLAND_DISPLAY`，X11 请检查 `DISPLAY`。设置环境变量不会让你的 shell 获得访问显示服务器的权限。

如果没有可用的显示后端，应用可能会以无头模式启动。

## 构建在 macOS 上报告 Metal 或 Xcode 错误 {#metal-or-xcode-errors}

如果 `xcrun` 找不到 `metal` 或 `metallib`，请检查当前选择的是哪个 Xcode 开发者目录：

```sh
xcode-select --print-path
```

如果该路径没有指向完整的 Xcode 安装，请遵循 [Xcode 设置步骤](./platforms/macos.md#system-dependencies)。独立的 Command Line Tools 不包含 GPUI 用来编译和链接 Metal 着色器的工具。

如果已选择完整 Xcode，但 `metal` 仍然失败，请在你的 Xcode 版本单独提供 Metal Toolchain 时安装它：

```sh
xcodebuild -downloadComponent MetalToolchain
```

如果下载因 Xcode 尚未完成设置而失败，请运行 `xcodebuild -runFirstLaunch`，然后重试下载。

修复 Xcode 设置后，重新构建应用。

## 链接器找不到 Linux 库 {#linux-link-errors}

将构建错误中缺失的库与你所在发行版的[软件包](./platforms/linux.md#system-dependencies)对应起来。安装开发包并重新构建。运行时包可能不包含你需要的头文件、`pkg-config` 元数据或链接器文件。
