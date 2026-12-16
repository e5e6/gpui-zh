这里是 [GPUI 文档](https://e5e6.github.io/gpui-zh/html/docs/docs/) 和部分 [Rust API 文档](https://e5e6.github.io/gpui-zh/html/api/gpui/) 的翻译，API 文档按模块组织以便学习。

# GPUI

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/zed-industries/gpui/blob/main/LICENSE-APACHE)
[![Crates.io](https://img.shields.io/crates/v/gpui.svg)](https://crates.io/crates/gpui)
[![Downloads](https://img.shields.io/crates/d/gpui.svg)](https://crates.io/crates/gpui)
[![Docs](https://docs.rs/gpui/badge.svg)](https://docs.rs/gpui)
[![Discord](https://img.shields.io/badge/discord-%23gpui-7389D8.svg?logo=discord&logoColor=ffffff)](https://discord.com/invite/zedindustries)

## 什么是 GPUI？

GPUI 是 [Zed](https://zed.dev) 和 [Delta](https://delta.dev) 的创造者推出的、面向 Rust 的 GPU 加速 UI 框架。它原生运行于 macOS、Windows、Linux，并通过 WebAssembly 在浏览器中运行（iOS 支持为实验性），以 Apache-2.0 许可免费开源。

## 1.0 之前的状态

GPUI 处于 1.0 之前，并随 Zed 和 Delta 积极演进，因此版本可能包含破坏性 API 变更。

**Rust 版本：** GPUI 不对最低支持的 Rust 版本（MSRV）作任何保证，并跟踪最新稳定版（`rustup update stable`）。

## 设计目标

* **快速：** 直接在各平台的图形 API（`Metal`、`DirectX 11`、`wgpu`、WebAssembly）上绘制，达到 120fps。
* **熟悉的布局与样式：** Flexbox 布局以及间距、颜色、边框和悬停状态，均以 Rust 方法调用编写，读起来像 Tailwind 类。
* **声明式视图，显式状态：** 视图像 React 一样根据状态构建元素树，但没有虚拟 DOM 或 hooks：更新普通 Rust 结构体，调用 `cx.notify()`，GPUI 就会绘制下一帧。
* **经生产验证：** 在桌面端和 Web 端每毫秒都在支撑 [Zed](https://zed.dev) 和 [Delta](https://delta.dev) 运行。

## 文档

* **[入门指南](https://e5e6.github.io/gpui-zh/html/docs/docs/)：** 设置平台工具链并打开你的第一个交互式窗口。
* **[文档](https://e5e6.github.io/gpui-zh/html/docs/docs/concepts/overview/)：** 关于实体、上下文、视图与元素、动作、异步、可访问性和测试的指南。
* **[GPUI Rust API 文档（`docs.rs`）](https://e5e6.github.io/gpui-zh/html/api/gpui/)：** 可搜索的参考文档，涵盖每个 GPUI 类型、trait 和样式方法。
* **[官方示例](https://github.com/zed-industries/gpui/tree/main/crates/gpui/examples)：** 可运行示例，涵盖布局、文本输入、虚拟化列表、自定义着色器、菜单和 AccessKit（`cargo run -p gpui --example hello_world`）。

## 可选依赖补丁

GPUI 的一些传递依赖存在 bug，这些 bug 已在 fork 中修复，但尚未进入 GPUI 目前可用的任何发布版本。GPUI 不会自行应用这些修复，因为 Cargo 会忽略依赖中的 `[patch]` 段。如果你需要某个修复，请将对应条目添加到应用的根 `Cargo.toml`：

```toml
[patch.crates-io]
# Linux：将空闲回调限制为每次事件循环分发约 10 ms，避免大量回调
# 饿死输入和显示事件。不在任何 calloop 发布版中。
calloop = { git = "https://github.com/zed-industries/calloop", rev = "3759371fee14c40066d64777e2a36b6ffcc22590" }

# Linux 和其他 EGL 用户：当 EGL 调用失败但 eglGetError 报告 EGL_SUCCESS
# （某些驱动会这样）时返回错误而不是 panic。未上游。
khronos-egl = { git = "https://github.com/zed-industries/khronos-egl", rev = "42214b36347b108fd9630ca6254b96dde59e04fe" }

# 启用 `screen-capture` 功能的 Windows：修复屏幕捕获源列表中的显示器名称。
# 上游已在 windows-capture 2.x 中修复
# （NiiightmareXD/windows-capture#148），但 scap 仍依赖 1.x。
windows-capture = { git = "https://github.com/zed-industries/windows-capture.git", rev = "f0d6c1b6691db75461b732f6d5ff56eed002eeb9" }

# 启用 `multithreaded` 功能的 Web：消除 wasm-bindgen 的警告：
# “初始化函数使用了已弃用的参数”，每个 worker 线程启动时都会记录。
# 没有它线程也能正常工作。未上游。
wasm_thread = { git = "https://github.com/zed-industries/wasm_thread", rev = "0cf96c7708dfb97ccf3da50347e25edcf75d6937" }
```

## 社区

在贡献或参与社区空间之前，请阅读 **[Zed 行为准则](https://zed.dev/code-of-conduct)**。

* **[Discord（`#gpui`）](https://discord.com/invite/zedindustries)：** 与其他构建者和 Zed 团队交流、提问并分享截图。
* **[GitHub Discussions](https://github.com/zed-industries/gpui/discussions)：** 提出想法、询问架构问题并分享项目。
* **[展示与生态（`gpui.rs`）](https://gpui.rs/community)：** 浏览用 GPUI 构建的应用和社区 crate，或将你自己的项目[添加到 awesome-gpui](https://github.com/zed-industries/awesome-gpui/blob/main/CONTRIBUTING.md)。

### 贡献

如果你愿意帮助改进 GPUI，请阅读 **[贡献指南](https://github.com/zed-industries/gpui/blob/main/CONTRIBUTING.md)**：

* 对于 bug 修复、文档和示例，请[开一个 issue](https://github.com/zed-industries/gpui/issues)并将你的 pull request 链接到它。
* 对于新的核心功能或架构变更，请先发起 [GitHub Discussion](https://github.com/zed-industries/gpui/discussions) 与维护者对齐。

## 致谢

GPUI 是 Zed 团队以及社区中所有贡献代码、平台修复、bug 报告、文档和生态 crate 的人共同的工作成果。

## 许可证

GPUI 免费、开源，并采用 **[Apache-2.0](https://github.com/zed-industries/gpui/blob/main/LICENSE-APACHE)** 许可。

捆绑字体在 [assets/fonts](https://github.com/zed-industries/gpui/tree/main/assets/fonts) 中有各自的许可证。[SVG 示例 artwork](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/svg/dragon.svg) 来自 [Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Dragon_clip_art.svg)，采用 [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) 许可。color-channel fixture 改编自 [Lucide Grip](https://lucide.dev/icons/grip)；请参阅其[许可证声明](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/image/color.svg.LICENSE)。
