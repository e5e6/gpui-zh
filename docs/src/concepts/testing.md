---
title: 测试
description: 测试 GPUI 实体、模拟输入并复现失败。
---

# 测试

在不打开桌面窗口的情况下测试实体和窗口行为。使用 GPUI 的测试框架模拟输入，并在不等待实际时间流逝的情况下驱动异步工作。

## 编写 GPUI 测试 {#write-a-gpui-test}

在 `gpui` 的开发依赖上启用 `test-support` 特性，并确保它与应用使用相同的 GPUI 版本。然后使用 [`#[gpui::test]`][test-macro] 标注测试。该宏会为 `fn` 或 `async fn` 提供测试上下文，并注册一个可用 `cargo test` 运行的标准 Rust 测试。

在仓库根目录运行[测试示例][testing-example]：

```sh
cargo test --manifest-path crates/gpui/Cargo.toml --example testing --features test-support
```

```rust
{{#include ../../../crates/gpui/examples/testing.rs:233:255}}
```

## 选择测试上下文 {#choose-a-test-context}

使用 `TestAppContext` 测试不需要窗口的代码。在 `basic_testing` 中，`cx.new` 创建实体，`update` 更改其状态，`read_with` 读取结果。测试在第二次更新中发出 `CounterEvent`。`Counter::new` 注册的订阅者会在更新闭包返回后、下一次断言之前将计数改为 `999`。

使用 `VisualTestContext` 测试窗口行为或渲染出的元素。使用测试中已打开的窗口调用 `VisualTestContext::from_window(window.into(), cx)`。视觉上下文的 `update` 方法会同时提供 `&mut Window` 和 `&mut App`。

## 模拟输入 {#simulate-input}

`test_counter_in_window` 通过计数器渲染出的焦点句柄分发 `Increment`，并检查其计数变为 `1`。这会测试元素树中的动作路由，而不依赖按键绑定或指针坐标。

```rust
{{#include ../../../crates/gpui/examples/testing.rs:260:282}}
```

- 使用 `simulate_click` 同时测试命中测试和点击处理程序。
- 使用 `simulate_keystrokes` 并传入以空格分隔的按键组合，例如 `"enter escape"`，来测试按键绑定和焦点。
- 使用 `simulate_input` 向拥有焦点的元素输入文本。

这些辅助方法在 GPUI 内部模拟输入。它们不会测试原生输入或屏幕阅读器集成。

## 运行排队的工作 {#run-queued-work}

在 `test_async_operations` 中，等待 `load` 会将计数设为 `100`。测试在更新后立即读取计数时，分离的 `reload` 尚未运行。`cx.run_until_parked()` 会驱动已就绪的工作，之后计数为 `150`。

```rust
{{#include ../../../crates/gpui/examples/testing.rs:287:308}}
```

如果测试因 `Parking forbidden` 失败，请检查是否有 future 在等待调度器无法驱动的工作，例如真实网络 I/O。最好用测试替身替换外部系统。以 `PENDING_TRACES=1` 重新运行，以查看每个挂起任务的创建位置。

对于有意等待 GPUI 无法控制的工作的测试，请调用 `cx.executor().allow_parking()`。在 `test_allow_parking` 中，这让测试可以等待从操作系统线程发送的值。

## 使用执行器定时器 {#use-executor-timers}

在 `TestAppContext` 上使用 `cx.executor().timer(duration)`，或在 `App` 上使用 `cx.background_executor().timer(duration)`，来安排一个可由 GPUI 测试时钟驱动的定时器。在 `TestAppContext` 上调用 `cx.run_until_parked()` 可在不推进时间的情况下启动已就绪的任务，然后调用 `cx.executor().advance_clock(duration)` 向前推进时钟。

> **注意：** 当可运行的工作耗尽后，`VisualTestContext::run_until_parked()` 可以推进到下一个 GPUI 定时器。检查定时器边界时，请使用 `TestAppContext` 将运行已就绪的工作与推进时间分开。

## 通过种子复现失败 {#reproduce-a-failure-by-seed}

使用多个种子运行测试，以检查不同的任务调度，以及宏提供的任意 `StdRng` 所产生的值。测试框架默认只运行一次，种子为 `0`。在示例中，`test_counter_random_operations` 在属性上设置 `iterations = 10`，并接收一个 `StdRng`，用于在递增和递减之间选择。设置 `ITERATIONS` 可以在不编辑测试的情况下遍历更多种子：

```sh
ITERATIONS=20 cargo test --manifest-path crates/gpui/Cargo.toml \
  --example testing --features test-support test_counter_random_operations
```

如果遍历报告 `failing seed: 7`，请用该种子和单次迭代重新运行同一个测试：

```sh
SEED=7 ITERATIONS=1 cargo test --manifest-path crates/gpui/Cargo.toml \
  --example testing --features test-support test_counter_random_operations -- --nocapture
```

在 PowerShell 中，请在运行 Cargo 命令前用 `$env:SEED = "7"` 和 `$env:ITERATIONS = "1"` 设置变量。

## 检查泄漏的实体 {#check-for-leaked-entities}

在要检查的工作开始前，用 `App::leak_detector_snapshot` 获取快照；工作结束后，调用 `App::assert_no_new_leaks`。从 `TestAppContext` 中，通过 `cx.update` 访问它们：

```rust
let snapshot = cx.update(|cx| cx.leak_detector_snapshot());
// Open and close the view under test.
cx.update(|cx| cx.assert_no_new_leaks(&snapshot));
```

如果存在仍持有强句柄、且在快照之后创建的实体，断言会 panic 并列出每个实体的类型。要检查单个实体，请在丢弃其最后一个强句柄后调用 `weak_entity.assert_released()`。

泄漏跟踪会为每个实体句柄增加记录开销，因此 `test-support` 不会编译它。未启用时，`assert_no_new_leaks` 不会检查任何内容，`assert_released` 也无法列出存活的句柄。使用 `leak-detection` 特性启用它，或在构建时设置 `GPUI_LEAK_DETECTION=1`：

```sh
GPUI_LEAK_DETECTION=1 cargo test -p your_app
```

同时设置 `LEAK_BACKTRACE=1`，让 panic 消息包含每个泄漏句柄创建时的回溯信息。

## 使用生成的输入测试属性 {#property-tests}

属性测试检验形如“对于任意输入 X，Y 都成立”的命题。使用 `#[gpui::property_test]` 代替 `#[gpui::test]`：GPUI 会用 [proptest][proptest] 生成函数的参数，并用不同的值多次运行测试主体。它通过 `test-support` 特性提供，与 `#[gpui::test]` 一样。

```rust
#[gpui::property_test]
fn take_respects_limit(#[strategy = 0..10usize] max: usize, text: String) {
    let truncated: String = text.chars().take(max).collect();
    assert!(truncated.chars().count() <= max);
}
```

每个参数使用其类型的 `Arbitrary` 实现，或使用通过 `#[strategy = ...]` 提供的策略。类型为 `&TestAppContext`、`&mut TestAppContext` 和 `BackgroundExecutor` 的参数与使用 `#[gpui::test]` 时一样可用，因此属性测试也可以驱动实体和窗口。

与接收 `StdRng` 相比，属性测试有两个优点：

- **收缩。** 当某个用例失败时，proptest 会搜索仍然会失败的最简输入并报告该输入。
- **更清晰的测试。** 输入在函数签名中声明，而不是在函数体内生成。

`#[gpui::property_test]` 拒绝 `StdRng` 参数，因为函数体内做出的随机选择无法收缩。当你能够预先生成所有输入时，使用属性测试。当测试必须根据它目前构建的状态做出随机决定时，改用带 `StdRng` 的 `#[gpui::test]`。

GPUI 从 `SEED`（默认为 `0`）为 proptest 提供种子，并从同一来源获取任务调度器的种子。运行是可复现的：用相同的 `SEED` 重新运行会得到相同的输入和任务顺序，更改它可以探索不同的输入和任务顺序。其他 proptest 选项（例如 `config = ProptestConfig::with_cases(500)`）可作为属性参数传入。

[test-macro]: https://docs.rs/gpui/latest/gpui/attr.test.html
[testing-example]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
[proptest]: https://proptest-rs.github.io/proptest/intro.html
