---
title: 动作与按键绑定
description: 理解动作、为它们绑定按键，并控制 GPUI 如何将它们路由到处理程序。
---

# 动作与按键绑定

动作是一个有名称的命令，例如 `editor::Save` 或 `text_input::Backspace`，由 Rust 类型表示。动作将*用户想要什么*与*如何请求*以及*由谁处理*分离开来：

- **按键绑定**将按键组合映射到动作。同一个动作也可以来自菜单、命令面板或你自己的代码。
- 元素上的**处理程序**决定动作执行什么。不同元素上的处理程序可以对同一动作作出不同响应。
- **焦点**决定哪些处理程序有资格响应。GPUI 沿[焦点路径](./focus.md#focus-path)路由动作，因此 Backspace 会编辑你正在输入的文本框，而不是窗口中的每个文本框。

由于动作有名称，绑定也可以从 JSON 按键映射加载，而无需更改 Rust 代码。如果你还没有阅读[焦点](./focus.md)，请先阅读；本章建立在其基础之上。

[输入示例][input] 将 Backspace 和其他编辑按键绑定到 `TextInput` 处理的动作。在仓库根目录运行：

```sh
cargo run --manifest-path crates/gpui/Cargo.toml --example input
```

## 定义动作 {#define-actions}

```rust
{{#include ../../../crates/gpui/examples/input.rs:19:37}}
```

`actions!` 声明不携带数据的动作。对于每个名称，它生成一个单元结构体（例如 `Backspace`），并以你传入的命名空间注册它，这里是 `text_input::Backspace`。命名空间使应用中不同部分的同名动作保持区分。

`actions!` 只创建单元结构体。对于携带数据的动作，请自行定义结构体并派生 `Action`：

```rust
#[derive(Clone, PartialEq, serde::Deserialize, schemars::JsonSchema, Action)]
#[action(namespace = editor)]
pub struct SelectNext {
    pub replace_newest: bool,
}
```

派生 `Action` 需要 `Clone` 和 `PartialEq`。带字段的动作还需要 `serde::Deserialize` 和 `schemars::JsonSchema`，以便 JSON 按键映射能提供其数据，例如 `["editor::SelectNext", { "replace_newest": true }]`。如果该动作只应在 Rust 中使用，可添加 `#[action(no_json)]` 去掉这些要求；你仍然可以用 `KeyBinding::new` 为其绑定按键。

## 处理动作 {#handle-actions}

```rust
{{#include ../../../crates/gpui/examples/input.rs:639:675}}
```

使用 `.on_action(...)` 在元素上注册处理程序。闭包动作参数的类型决定它处理哪个动作：`Self::backspace` 接收 `&Backspace`，因此它会在 `text_input::Backspace` 触发时运行。用 `cx.listener(...)` 包装处理程序，使其拥有对视图及其 `Context<T>` 的可变访问权。

只有当元素位于焦点路径上时，处理程序才会接收由键盘触发的动作。这正是同一个元素还要调用 `.track_focus(...)` 的原因：一旦文本输入框获得焦点，它的处理程序就有资格响应。

无论当前焦点在哪里都要处理某个动作时，请在 `App` 上使用 `cx.on_action(...)` 注册它。这些全局处理程序只有在焦点路径上没有任何元素处理该动作时才会运行，因此非常适合 Quit 等应用级命令。

## 绑定按键 {#bind-keys}

```rust
{{#include ../../../crates/gpui/examples/input.rs:757:771}}
```

在 `App` 上调用 `cx.bind_keys(...)` 来添加绑定。每个 `KeyBinding::new(...)` 接收：

1. 一个按键组合，例如 `"cmd-a"`，或以空格分隔的序列，例如 `"cmd-k cmd-s"`。
2. 要分发的动作值。
3. 可选的按键上下文谓词。`None` 表示该绑定在焦点所在的任何位置都适用。

绑定只会生成动作。如果焦点路径上没有元素处理该动作，也没有全局处理程序，那么按下按键不会有任何效果。

### 按键上下文 {#key-contexts}

按键上下文将绑定限制在 UI 的某一部分。使用 `.key_context("Counter")` 在元素上设置它，然后用 `Some("Counter")` 绑定。只有当带有该上下文的元素位于焦点路径上时，绑定才会匹配。[测试示例][testing] 用它来处理方向键。

按键上下文让相同的按键在不同位置具有不同含义：Enter 可以在表单中提交，也可以在编辑器中插入换行。设置按键上下文不会让元素获得焦点，也不会注册处理程序。

## 理解分发顺序 {#dispatch-order}

### 哪个绑定胜出 {#binding-precedence}

当多个绑定匹配同一个按键组合时，GPUI 优先选择按键上下文在焦点路径上最深的那个。没有上下文的绑定视为在最深层匹配。在相同深度的绑定中，后添加的胜出，用户按键映射就是这样覆盖默认值的。

GPUI 分发胜出绑定对应的动作。如果没有处理程序处理它，GPUI 会尝试下一个匹配的绑定。当一个按键组合可能是更长序列的开头时，GPUI 会短暂等待下一个按键组合再作决定。

### 捕获与冒泡 {#capture-and-bubble}

GPUI 沿焦点路径分两个阶段投递动作：

1. **捕获**，从窗口根向下到拥有焦点的元素。用 `.capture_action(...)` 注册这些处理程序。当父元素需要在子元素之前查看或拦截动作时使用捕获。
2. **冒泡**，从拥有焦点的元素向上回到根。用 `.on_action(...)` 注册这些处理程序。大多数处理程序使用这个阶段，因此最具体的元素首先有机会响应。

两个阶段的默认行为相反：

| 阶段 | 注册方法          | 处理程序运行后 | 如何改变                     |
| ---- | ----------------- | -------------- | ---------------------------- |
| 捕获 | `.capture_action` | 继续分发       | 调用 `cx.stop_propagation()` |
| 冒泡 | `.on_action`      | 停止分发       | 调用 `cx.propagate()`        |

捕获处理程序通常只观察而不认领动作。冒泡处理程序通常*就是*处理者，因此动作会在此停止，除非它调用 `cx.propagate()`。通过 `cx.on_action` 注册的全局处理程序会在冒泡阶段到达根之后运行。

## 从代码分发动作 {#dispatch-from-code}

要像用户按下按键那样分发动作，请调用
`window.dispatch_action(Backspace.boxed_clone(), cx)`。GPUI 会在调用时记录哪个元素拥有焦点，然后在当前更新结束后从该元素开始分发动作。若要改为发送给特定元素，请在该元素的 `FocusHandle` 上调用 `handle.dispatch_action(&action, window, cx)`。这会在不移动焦点的情况下从该元素开始分发。[窗口测试](./testing.md#simulate-input) 用它将 `Increment` 发送给计数器。

这两个方法都不会查找按键绑定，因此按键上下文不适用。

[input]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/input.rs
[testing]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
