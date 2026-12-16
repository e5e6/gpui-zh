---
title: "视图与元素"
description: "构建、设置样式并处理 GPUI 元素树中的输入。"
---

# 视图与元素

使用视图根据你在帧之间保留的状态绘制 UI。在 `render` 中，基于当前状态构建元素树。GPUI 会布局并绘制这棵树，并将输入路由到其处理程序。

## 使用 `Render` 渲染视图 {#render-a-view}

[输入示例][input] 绘制了一个 `TextInput` 视图。它的 `render` 方法为输入框、输入处理程序以及绘制文本的自定义元素构建元素树。

```rust
{{#include ../../../crates/gpui/examples/input.rs:639:675}}
```

视图是一种类型实现了 `Render` 的 `Entity<T>`。其 `render` 方法会收到 `&mut self`、GPUI 正在绘制的窗口，以及实体的 `Context<T>`。`TextInput` 将内容和选区保存在视图上。`TextElement` 通过 `cx.entity()` 获取句柄，以便在布局和绘制期间访问同一份状态。

## 使用 `RenderOnce` 构建组件 {#render-once}

[数据表示例][data-table] 为它渲染的每一行构建一个 `TableRow` 组件。每一行都会收到一个索引和一份共享的引文。

```rust
{{#include ../../../crates/gpui/examples/data_table.rs:143:147}}
```

```rust
{{#include ../../../crates/gpui/examples/data_table.rs:239:256}}
```

对于在构建元素树时构造的组件，请使用 `RenderOnce`。其 `render` 方法会消耗 `self`，并收到 `&mut App` 而不是实体专属上下文。派生 `IntoElement`，以便将组件直接传给 `.child(...)`，或像表格那样从 `uniform_list` 的条目构建器返回行。需要跨渲染保持的状态应保存在视图或其他实体中，组件需要的值则作为字段传入。

## 为 `div` 设置样式并添加子元素 {#style-a-div}

`div()` 是通用容器。链式调用 Tailwind 风格的方法（例如 `.flex()`、`.flex_row()` 和 `.px_2()`）来设置布局和间距。使用 `.child(...)` 添加一个子元素（如 `TextInput` 对 `TextElement` 所做的那样），或使用 `.children(...)` 添加多个子元素（如 `TableRow` 对其单元格所做的那样）。

当条件为真时，使用 `.when(condition, ...)` 应用构建器更改；当需要可选值时，使用 `.when_some(option, ...)` 应用更改。

## 使用 `cx.listener` 处理输入 {#handle-input}

输入处理程序通常收到事件、`&mut Window` 和 `&mut App`。用 `cx.listener(...)` 包装它，使视图的处理程序收到 `&mut T` 和 `&mut Context<T>`，如 `TextInput` 对其鼠标和动作处理程序所做的那样。要附加 `.on_click(...)` 处理程序，请先给 `div` 设置 `.id(...)`。当更新影响 UI 时，调用 `cx.notify()`。

## 何时编写自定义 `Element` {#custom-element}

从内置元素和 `RenderOnce` 组件开始。当你需要以这些构建器不支持的方式控制布局、预绘制或绘制时，实现
[`Element`](https://docs.rs/gpui/latest/gpui/trait.Element.html)。`TextElement` 负责排版并绘制输入框的文本，同时绘制选区和光标。

[input]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/input.rs
[data-table]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/data_table.rs
