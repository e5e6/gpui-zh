---
title: 无障碍
description: 让 GPUI 控件可用于屏幕阅读器和其他工具。
---

# 无障碍

让你的控件可用于屏幕阅读器和其他辅助工具。为每个控件提供角色、名称，以及工具所需的状态和动作。GPUI 通过 [AccessKit] 将这些信息暴露给操作系统。

这些 API 涵盖以编程方式提供的无障碍信息。同时也要提供可读的对比度、可调整的字号、减少动态效果和键盘导航。

从仓库根目录运行[无障碍示例][a11y-example]：

```sh
cargo run --manifest-path crates/gpui/Cargo.toml --example a11y
```

使用 Tab 和 Shift-Tab 在控件之间移动。在屏幕阅读器中找到计数器，更改其值，并激活 **Reset counter**。

## 描述界面 {#describe-your-interface}

使用无障碍树来描述控件，而不依赖绘制方式。屏幕阅读器可以读出获得焦点的按钮，语音控制也可以请求激活同一个按钮。

### 为元素提供稳定 ID {#give-elements-stable-ids}

通过 `.id("reset")` 等调用设置局部 [`ElementId`]。GPUI 会将它与祖先的 ID 组合成 [`GlobalElementId`]。在示例中，重置按钮和数字调节按钮拥有相同的 `"root"` 祖先。没有 ID 的包装器不会加入路径。

同一帧内每个全局 ID 必须唯一，并且对于同一个控件跨帧保持稳定。如果你在标签或值变化时更改 ID，辅助技术会看到一次移除和一次添加，而不是更新。在可重排列表中，请使用条目数据中的 ID，而不是条目位置。

### 设置角色、名称和状态 {#set-roles-names-and-state}

对于表示控件的 `div`，调用 `.id()` 并通过 `.role()` 设置角色。仅给 `div` 提供 ID 不会使它出现在无障碍树中。例如，按钮使用 `Role::Button`，开关使用 `Role::Switch`。

使用 `.aria_label()` 为控件提供无障碍名称。示例为可见标签是 “Reset” 的按钮使用 “Reset counter” 作为名称。

```rust
{{#include ../../../crates/gpui/examples/a11y.rs:139:154}}
```

尽量保持名称稳定，并单独暴露变化的状态。例如，开关的名称是 “Enable feature”，并通过 `.aria_toggled()` 暴露其状态。数字调节按钮使用 `.aria_numeric_value()` 和 `.aria_min_numeric_value()` 暴露当前值和下限。

### 为重复文本提供唯一 ID {#give-repeated-text-unique-ids}

当你在循环中调用 `text!` 时，通过 `text!(id = item_id, label)` 传入显式 ID，或为每个文本元素提供一个带稳定条目 ID 的父元素。该宏构建的 `Text` 元素的默认 ID 来自调用位置，而不是文本内容。来自同一调用位置的条目如果共享相同的祖先 ID，就会发生冲突。在示例的固定任务列表中，为每个父元素设置 `.id(("task", i))` 可以让重复的 `text!` 调用保持区分。

如果父控件已经提供了无障碍名称，可以使用 `Text::new_inaccessible` 绘制标签，而不用向树中添加单独的文本条目。

## 处理来自辅助技术的动作 {#handle-accessible-actions}

辅助技术会向特定元素发送 `AccessibleAction`。这与通过按键绑定分发的 GPUI [`Action`][gpui-action] 不同。

对于需要响应指针点击和无障碍点击的控件，使用 [`.on_click()`][click]。对于其他动作，注册 `.on_a11y_action()` 处理程序。示例中的数字调节按钮注册了 `AccessibleAction::Increment` 和 `AccessibleAction::Decrement`。Increment 与指针点击一样加一。Decrement 减一，但不会让计数低于零。

```rust
{{#include ../../../crates/gpui/examples/a11y.rs:106:129}}
```

在视图发生变化时调用 `cx.notify()`，以便下一帧报告新值。

角色不会自动添加键盘行为或管理焦点。让交互控件可以通过键盘到达，提供可见的焦点，并确保键盘输入和辅助输入执行与指针输入相同的操作。示例在控件上使用 `.tab_stop(true)`，并在根节点处理 Tab 和 Shift-Tab 来移动焦点。

## 暴露合成子节点 {#synthetic-children}

当一个自定义 `Element` 需要暴露多个无障碍节点时，实现 `Element::a11y_synthetic_children`。例如，将文本输入的文本片段作为子节点暴露，让辅助工具能够描述文本及其选区。

在预绘制之后添加这些节点，此时布局信息已经可用。使用 `A11ySubtreeBuilder` 分配稳定的合成 ID、添加子节点，并在其父节点上设置属性，例如文本选区。

## 平台支持 {#platform-support}

GPUI 为 macOS 原生无障碍、Windows UI Automation 和 Linux AT-SPI 提供 AccessKit 适配器。Linux 适配器同时接入了 Wayland 和 X11 后端。用户可以访问哪些角色、状态和动作取决于平台和辅助工具。

在发布到的每个桌面平台上进行测试。使用 VoiceOver、Narrator 或 Orca 等屏幕阅读器导航到控件。检查阅读器是否读出控件名称和状态、控件是否可以激活，以及 UI 变化时焦点是否保持可预测。

[AccessKit]: https://accesskit.dev/
[a11y-example]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/a11y.rs
[`ElementId`]: https://docs.rs/gpui/latest/gpui/enum.ElementId.html
[`GlobalElementId`]: https://docs.rs/gpui/latest/gpui/struct.GlobalElementId.html
[gpui-action]: https://docs.rs/gpui/latest/gpui/trait.Action.html
[click]: https://docs.rs/gpui/latest/gpui/trait.StatefulInteractiveElement.html#method.on_click
