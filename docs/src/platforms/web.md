---
title: Web
description: 在浏览器中运行 GPUI 示例，并提供多线程 WebAssembly 构建。
---

# Web

GPUI 应用以 WebAssembly 形式在浏览器中运行。请使用支持 WebGPU 或 WebGL2 的浏览器。

## 运行示例库 {#run-the-gallery}

安装 [rustup](https://rustup.rs/) 和 [Trunk](https://trunkrs.dev/)，然后从 GPUI 仓库根目录运行以下命令：

```sh
cd crates/gpui_platform_web/examples/hello_web
trunk serve
```

打开[本地示例库](http://localhost:8080/)并选择 **Hello world**。Trunk 会在你编辑源文件时重新构建示例并刷新页面。

## 提供多线程构建 {#serve-a-multithreaded-build}

示例库的 worker 通过 `SharedArrayBuffer` 共享 WebAssembly 内存。为此，浏览器要求安全上下文和跨源隔离。Trunk 会在 localhost 上设置所需的响应头。自行托管示例库时，请通过 HTTPS 提供服务，并配置服务器发送：

```text
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```

如果 worker 无法启动，请在浏览器控制台检查 `window.crossOriginIsolated`。它应该为 `true`。如果不是，请先检查页面的响应头，再调试 Rust 代码。
