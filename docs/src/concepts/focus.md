---
title: 焦点
description: 理解哪个元素接收键盘输入，以及如何移动焦点。
---

# 焦点

焦点是 GPUI 用来跟踪用户正在与窗口哪个部分交互的机制。每个窗口最多有一个拥有焦点的元素，GPUI 用它决定平台输入由谁处理：输入的文本、按键、按键绑定以及它们产生的[动作](./actions.md)都从拥有焦点的元素开始。如果没有元素拥有焦点，它们从窗口的根开始。

这就是为什么同一个按键绑定在不同位置可以表示不同的含义。按 Backspace 会编辑你正在输入的文本框，而不是窗口中的每个文本框，因为只有一个文本框拥有焦点。

## 焦点句柄 {#focus-handles}

`FocusHandle` 描述一个焦点位置：一个稳定的标识，GPUI 用它作为焦点状态的引用。你在渲染元素时把句柄附加到元素上，调用句柄来将焦点移动到那里，并向句柄查询它是否拥有焦点。克隆 `FocusHandle` 会得到指向同一焦点位置的另一个引用，因此父元素可以保留一个克隆来让子元素获得焦点。

当你构造需要焦点的类型时，用 `cx.focus_handle()` 创建句柄并保存在字段中。[输入示例][input] 为 `TextInput` 提供了自己的句柄：

```rust
let text_input = cx.new(|cx| TextInput {
    focus_handle: cx.focus_handle(),
    // ...other fields
});
```

然后在渲染时用 `.track_focus(&handle)` 附加它。多个元素可以跟踪同一个句柄。点击其中任意一个都会让该句柄获得焦点，但动作只从其中一个元素开始：当前帧中最后一个跟踪该句柄的元素。

拥有焦点句柄的类型可以实现 `Focusable` trait，该 trait 返回这个句柄。当 `T` 实现 `Focusable` 时，GPUI 会为 `Entity<T>` 实现 `Focusable`，因此其他代码可以调用 `entity.focus_handle(cx)`，而无需了解该类型的字段。`cx.focus_view(&entity, window)` 和 `cx.focus_self(window)` 等辅助方法需要这一点：

```rust
{{#include ../../../crates/gpui/examples/input.rs:677:681}}
```

## 焦点路径 {#focus-path}

焦点路径是从窗口根到拥有焦点的元素这段元素链。GPUI 将其用于两件事：

- **分发动作。** 注册在路径中任意元素上的处理程序都可以收到动作，[动作与按键绑定](./actions.md#dispatch-order) 对此有说明。
- **匹配按键绑定。** 带按键上下文的绑定（例如 `Some("Editor")`）只有在路径中有元素通过 `.key_context("Editor")` 设置该上下文时才会生效。

不在焦点路径上的元素（例如拥有焦点元素的兄弟元素）不会收到由键盘分发的动作。如果拥有焦点的句柄没有附加到当前帧中的任何元素上，例如因为视图停止渲染它，那么分发会从窗口的根开始。

## 移动焦点 {#move-focus}

焦点会在以下情况下发生变化：

- **你聚焦一个句柄。** 调用 `window.focus(&handle, cx)` 或 `handle.focus(window, cx)`。输入示例在打开窗口后让文本输入框获得焦点，因此无需先点击即可输入。
- **用户点击可聚焦元素。** 点击一个跟踪句柄的元素会让该句柄获得焦点。当可聚焦元素相互嵌套时，指针下方最内层的元素获得焦点。
- **你移动到下一个或上一个制表位。** `window.focus_next(cx)` 和 `window.focus_prev(cx)` 会在标记了 `.tab_stop(true)` 的句柄之间移动，顺序由 `.tab_index(...)` 决定。GPUI 不会替你绑定 Tab；请在你自己绑定的 Tab 和 Shift-Tab 中调用它们。
- **你取消焦点。** `window.blur(cx)` 会让窗口中没有元素拥有焦点。

## 检查并观察焦点 {#check-focus}

在渲染或绘制期间，向句柄询问焦点状态以设置元素样式：

- `handle.is_focused(window)`：此句柄拥有焦点。
- `handle.contains_focused(window, cx)`：此句柄或其某个后代拥有焦点。
- `handle.within_focused(window, cx)`：此元素拥有焦点，或位于拥有焦点的元素内部。

输入示例只在 `focus_handle.is_focused(window)` 为 true 时绘制光标。

要在焦点变化时作出响应，请在实体的上下文上注册监听器。当该句柄本身获得或失去焦点时，`cx.on_focus` 和 `cx.on_blur` 会触发。在其后代获得或失去焦点时，`cx.on_focus_in` 和 `cx.on_focus_out` 也会触发。当窗口内没有任何元素拥有焦点时，`cx.on_focus_lost` 会触发，你可以借此决定将焦点恢复到何处。与其他监听器一样，每个监听器都返回一个 [`Subscription`](./entities.md#observe-state-changes)。

[input]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/input.rs
