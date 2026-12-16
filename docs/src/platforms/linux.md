---
title: Linux
description: 在 Wayland 或 X11 上构建并运行 GPUI 应用。
---

# Linux

安装所在发行版的系统包，并为 Wayland 或 X11 桌面启用对应的 GPUI 后端。

## 支持的版本 {#supported-versions}

使用[最新 stable Rust](../installation.md#requirements) 以及提供兼容 Vulkan 或 OpenGL 适配器的图形驱动程序。GPUI 在 Linux 上支持 Wayland 和 X11。

如果你分发二进制文件，请在计划支持的最旧系统上测试它。GPUI 没有规定最低的发行版、内核或 glibc 版本。

## 系统依赖 {#system-dependencies}

运行适用于你发行版的命令，以安装原生构建工具、Fontconfig、两个后端所需的库以及 Vulkan 加载器。请使用发行版的软件包单独安装 GPU 驱动程序。

### Debian 和 Ubuntu (apt) {#apt}

```sh
sudo apt update
sudo apt install build-essential pkg-config libfontconfig-dev \
  libwayland-dev libxkbcommon-dev libxcb1-dev libxkbcommon-x11-dev libvulkan1
```

### Fedora (dnf) {#dnf}

```sh
sudo dnf install gcc pkgconf-pkg-config fontconfig-devel \
  wayland-devel libxkbcommon-devel libxcb-devel libxkbcommon-x11-devel \
  vulkan-loader
```

### Arch Linux (pacman) {#pacman}

```sh
sudo pacman -Syu --needed gcc pkgconf fontconfig \
  wayland libxkbcommon libxcb libxkbcommon-x11 vulkan-icd-loader
```

## `gpui_platform` 特性 {#gpui-platform-features}

在 `Cargo.toml` 中至少启用以下一个 `gpui_platform` 特性才能打开窗口。两者默认都未启用。

- `wayland` 连接到 Wayland 合成器。
- `x11` 连接到 X 服务器；在可用时也包括 XWayland。

同时启用两者可支持任一后端。每个特性都会引入渲染器和文本系统，因此在 Linux 上不需要 `font-kit`。

## 平台说明 {#platform-notes}

- 从图形会话中运行应用。同时启用两个后端时，如果 `WAYLAND_DISPLAY` 已设置且非空，GPUI 会选择 Wayland。否则，如果 `DISPLAY` 已设置且非空，它会选择 X11。如果所选显示服务不可达，GPUI 不会尝试另一个后端。
- 使用支持 `xdg-shell` 的 Wayland 合成器。分数缩放等功能需要额外的协议，并非所有合成器都支持。
- 要使用原生文件对话框，请为桌面会话安装 `xdg-desktop-portal` 以及提供文件选择器的门户后端。基本的 GPUI 窗口不需要门户。

## 故障排查 {#troubleshooting}

- [没有窗口打开](../troubleshooting.md#no-linux-window)
- [链接器找不到 Linux 库](../troubleshooting.md#linux-link-errors)
