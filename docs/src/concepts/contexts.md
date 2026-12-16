---
title: "上下文"
description: "选择访问 GPUI 状态和服务所需的上下文。"
---

# 上下文

使用回调的 `cx` 参数来访问实体和应用服务。如果回调需要操作窗口，通常还会同时收到 `window` 和 `cx`。

## `App` {#app}

使用根上下文 `App` 创建实体、打开窗口、注册按键绑定，或访问应用级状态和服务。传给 `Application::run` 的回调会收到 `&mut App`。

## `Context<T>` {#entity-context}

使用 `Context<T>` 为实体通知观察者、发出事件或注册监听器。当你构建或更新类型为 `T` 的实体，或渲染该类型的视图时，你会收到 `&mut Context<T>`。

当函数签名不需要实体专属上下文时，使用 `&App` 或 `&mut App`。`Context<T>` 会解引用为 `App`，因此可以配合对应的借用方式传给这两种签名。

## `Window` {#window}

使用 `Window` 访问窗口的焦点和输入状态。`Window` 不是上下文。如果函数还需要应用状态，请单独传入 `cx`，并将 `window` 放在前面，以匹配 GPUI 的回调签名。若之后要访问窗口，请配合 `cx` 调用 `WindowHandle::update`。

## `AsyncApp` 和 `AsyncWindowContext` {#async-contexts}

使用 `cx.spawn` 在异步闭包中接收 `&mut AsyncApp`。如果任务还需要当前窗口，请在 `Context<T>` 上调用 `cx.spawn_in(window, ...)`，以接收 `&mut AsyncWindowContext`。

这两种异步上下文都可以跨 `.await` 点持有。需要在短同步回调中使用 `App` 或 `Window` 时，再借用它们。请处理窗口操作的错误：任务等待期间窗口可能已经关闭。

## 选择上下文 {#choose-a-context}

| 上下文或参数         | 获取位置                               | 可以执行的操作                                 |
| -------------------- | -------------------------------------- | ---------------------------------------------- |
| `App`                | 应用启动和应用程序级回调               | 打开窗口、读取和更新实体、访问应用级状态       |
| `Context<T>`         | 实体构造、更新和渲染                   | 访问 `App`、通知观察者、发出事件               |
| `Window`             | 渲染、输入回调和窗口更新               | 访问窗口状态并管理焦点                         |
| `AsyncApp`           | `cx.spawn`                             | 在 `.await` 之后回到应用状态                   |
| `AsyncWindowContext` | `Context<T>` 上的 `cx.spawn_in(window, ...)` | 在 `.await` 之后回到应用和窗口状态        |

## 使用内部的 `cx` {#use-the-inner-cx}

调用 `entity.update(cx, |state, cx| ...)` 或
`window_handle.update(cx, |view, window, cx| ...)` 时，请使用传入闭包的 `cx`。外部的 `cx` 已经被更新调用的借用占用。将两个参数都命名为 `cx`，可以让 Rust 的变量遮蔽把调用指向当前上下文。

在[输入示例][input]中，`window` 初始是一个 `WindowHandle`。在回调内部，`window` 是借用的 `Window`，而 `cx` 是根视图的 `Context<InputExample>`：

```rust
{{#include ../../../crates/gpui/examples/input.rs:817:820}}
```

[input]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/input.rs
