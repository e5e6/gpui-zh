---
title: 安装
description: 设置 Rust、将 GPUI 添加到项目，并运行你的第一个窗口。
---

# 安装

安装 Rust 和操作系统依赖，然后将 GPUI 添加到你的项目。

## 要求 {#requirements}

如果尚未安装 [rustup](https://rustup.rs/)，请安装它，然后更新到最新 stable Rust 并将其设为默认值：

```sh
rustup update stable
rustup default stable
```

## 系统依赖 {#system-dependencies}

- [macOS](./platforms/macos.md#system-dependencies)：安装并选择 Xcode，以获取 Metal 着色器工具。
- [Windows](./platforms/windows.md#system-dependencies)：为 Rust MSVC 工具链安装 MSVC C++ 生成工具和 Windows SDK。
- [Linux](./platforms/linux.md#system-dependencies)：安装后端所需的原生开发包和图形驱动程序。

## 添加 crate {#add-the-crates}

在项目文件夹中，使用桌面平台特性添加两个 crate：

```sh
cargo add gpui gpui_platform --features gpui_platform/font-kit,gpui_platform/wayland,gpui_platform/x11
```

在独立应用中使用 `gpui_platform::application()` 来选择操作系统的原生后端。如果你编写的是将应用启动留给调用者的库，只依赖 `gpui` 即可使用应用、窗口和 UI API。

若要改用本地 GPUI 副本，请遵循[源码检出说明](./quick-start.md#from-source)。

## `gpui_platform` 特性 {#platform-features}

如果只面向一个操作系统，只启用你需要的特性：

| 操作系统 | 特性                      | 说明                         |
| -------- | ------------------------- | ---------------------------- |
| macOS    | `font-kit`                | 绘制文本字形所必需。         |
| Windows  | 无                        | 使用 Win32 和 DirectWrite。  |
| Linux    | `wayland`、`x11` 或两者   | 显示窗口所必需。             |

可选特性：

- `screen-capture` 启用 GPUI 的屏幕捕获 API，以及平台支持时的实现。
- `inspector` 启用 GPUI 的元素检查器。
- `test-support` 启用 GPUI 的测试 API。

## 验证安装 {#verify-the-installation}

在项目中使用[快速开始示例](./quick-start.md#write-main)。从项目文件夹运行 `cargo run`，确认窗口能够打开并显示文本。
