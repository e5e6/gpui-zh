---
title: Windows
description: 设置 MSVC 和 Windows SDK，在 Windows 上构建并运行 GPUI 应用。
---

# Windows

安装 MSVC C++ 生成工具和 Windows SDK，以构建 GPUI 应用。

## 支持的版本 {#supported-versions}

在计划支持的最旧 Windows 版本上测试应用。用于构建的 Windows SDK 版本不是最低运行时版本。

## 系统依赖 {#system-dependencies}

1. 使用 [Visual Studio Installer](https://visualstudio.microsoft.com/downloads/)，在 Visual Studio 或
   [Build Tools for Visual Studio](https://visualstudio.microsoft.com/visual-cpp-build-tools/) 中安装 **使用 C++ 的桌面开发**。选择适用于目标架构的 MSVC C++ 工具和 Windows 10 或 Windows 11 SDK。

   如果下载的是 `vs_BuildTools.exe`，请在下载文件夹中用 PowerShell 运行以下命令选择工作负载：

   ```powershell
   .\vs_BuildTools.exe --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended
   ```

2. 从开始菜单打开匹配的 **Developer PowerShell** 或 **Native Tools Command Prompt**，以便 MSVC 工具可用。
3. [安装或更新 stable Rust](../installation.md#requirements)，然后在开发者 shell 中检查当前启用的工具链和链接器：

   ```sh
   rustc -vV
   where.exe link.exe
   ```

   对于本机构建，`host` 行应显示 `x86_64-pc-windows-msvc` 或 `aarch64-pc-windows-msvc`。确保第一个 `link.exe` 结果位于你的 Visual Studio 或 Build Tools 安装目录下，而不是 Git 或 MSYS 文件夹。这些步骤不涵盖 GNU 工具链。

## `gpui_platform` 特性 {#gpui-platform-features}

对于 Win32 窗口、Direct3D 11 图形和 DirectWrite 文本，使用不带额外特性的 `gpui_platform`。`font-kit` 在 Windows 上没有效果。

## 平台说明 {#platform-notes}

使用支持 Direct3D 11 的 GPU 和驱动程序。对于本机 `--release` 构建，GPUI 使用 Windows SDK 中的 `fxc.exe` 编译并嵌入着色器。默认的调试构建在构建时不使用 `fxc.exe`。

## 故障排查 {#troubleshooting}

- 如果 Cargo 找不到 `link.exe`，请确认已安装 C++ 工作负载，并重新打开开发者 shell。
- 如果 release 构建无法运行 `fxc.exe`，请确认你的 Windows SDK 包含它。即使它不在 `PATH` 中，GPUI 也能在已安装的 SDK 中找到它。如果 GPUI 仍然找不到它，请将 `GPUI_FXC_PATH` 设置为 `fxc.exe` 的完整路径。

关于一般的构建错误，请参阅[故障排查](../troubleshooting.md)。
