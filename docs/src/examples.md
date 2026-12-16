---
title: 示例库
description: 查找 GPUI 在窗口、输入、布局和自定义绘制方面的示例。
---

# 示例库

若要打开窗口并尝试交互式计数器，请从 GPUI 仓库根目录运行 `hello_world` 和 `testing`。启动第二个应用前先关闭第一个。

```sh
cargo run --manifest-path crates/gpui/Cargo.toml --example hello_world
cargo run --manifest-path crates/gpui/Cargo.toml --example testing
```

[快速开始](./quick-start.md)为新的桌面应用改编了这些示例。

## 查找框架示例 {#framework-examples}

选择下面的示例。在 GPUI crate 文件夹（`crates/gpui`）中按名称运行它，或在该 crate 的 `examples/` 文件夹中打开其源码：

```sh
cargo run --example uniform_list
```

### 布局与文本 {#layout-and-text}

- `hello_world`: 设置问候语样式，并排列一行彩色方块。
- `grid_layout`: 使用网格布局将元素放入行列。
- `text`: 为文本应用样式。
- `text_layout`: 比较文本对齐、字重和装饰。
- `text_wrapper`: 查看容器宽度变化时文本在哪里换行。
- `uniform_list`: 渲染长列表中的可见行。
- `data_table`: 将虚拟化行与列和自定义滚动条组合在一起。
- `list_example`: 在内容变化时让列表保持底部对齐。
- `tree`: 渲染深度嵌套的元素树。

### 输入与焦点 {#input-and-focus}

- `input`: 实现文本编辑、选区和剪贴板动作。
- `focus_visible`: 为键盘导航绘制焦点指示器。
- `tab_stop`: 使用 `Tab` 在控件之间移动焦点。
- `drag_drop`: 将条目从拖动源移动到放置目标。
- `mouse_pressure`: 读取支持压力报告的设备上的压力。
- `scrollable`: 在限定区域内滚动内容。
- `anchor`: 将一个元素相对于锚点定位。
- `popover`: 将浮动层置于其他内容之上。
- `a11y`: 向辅助技术暴露控件及其动作。
- `testing`: 在窗口测试中演练焦点和动作。
- `view_example`: 在一个窗口中组合文本输入视图和编辑器视图。
- `active_state_bug`: 隔离按钮的悬停和按下样式。

### 绘图、图像与动画 {#drawing}

- `painting`: 在画布上绘制路径。
- `paths_bench`: 测量路径渲染。
- `gradient`: 比较不同色彩空间中的渐变。
- `pattern`: 用重复图案填充背景。
- `opacity`: 更改元素内容的透出程度。
- `shadow`: 比较元素上的盒阴影。
- `image`: 加载并调整本地和远程图像的大小。
- `image_gallery`: 在示例库中共享缓存图像。
- `image_loading`: 在图像可用前显示加载状态。
- `gif_viewer`: 显示动态 GIF。
- `svg`: 渲染矢量资源。
- `animation`: 随时间对元素进行动画和变换。
- `svg_animation`: 比较对 SVG 进行动画的不同方式并观察渲染次数。

### 窗口与应用行为 {#windows}

- `window`: 打开普通、对话框、弹出和浮动窗口。
- `window_positioning`: 更改窗口的打开位置。
- `window_movable`: 比较有和没有可拖动标题栏的窗口。
- `window_shadow`: 自定义窗口阴影。
- `on_window_close_quit`: 在窗口关闭时退出应用。
- `move_entity_between_windows`: 在另一个窗口中显示同一个视图。
- `set_menus`: 将应用菜单连接到动作。
- `system_notifications`: 发送、替换和关闭操作系统通知。
- `layer_shell`: 在兼容的 Linux 合成器上打开 layer-shell 表面。
- `toggle_headless`: 在不丢弃应用状态的情况下附加和分离 Linux 显示。
- `native_view`: 在 macOS 窗口中嵌入原生 Web 视图。
- `native_view_appkit_field`: 在 GPUI 和原生 macOS 控件之间移动键盘输入。
- `ownership_post`: 追踪实体如何共享状态。

## 在浏览器中尝试示例 {#browser-gallery}

[启动浏览器示例库](./platforms/web.md#run-the-gallery)，无需构建桌面应用即可尝试一组示例。选择 **Input** 编辑并选择文本，或选择 **Prime sieve** 查看后台工作。
