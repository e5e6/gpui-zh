---
title: 异步与后台工作
description: 在 UI 线程之外运行工作、用结果更新视图，并控制任务生命周期。
---

# 异步与后台工作

在后台执行器上运行阻塞式 I/O 或耗时的计算，以便 GPUI 能继续绘制和处理输入。在前台任务中等待结果，然后更新视图。

[测试示例][testing] 使用前台任务来设置并重新加载计数器。在仓库根目录运行：

```sh
cargo run --manifest-path crates/gpui/Cargo.toml --example testing
```

点击 **Load** 将计数设为 `100`，然后点击 **Reload** 加上 `50`。这些任务通过改变计数来模拟加载，并不执行 I/O。

```rust
{{#include ../../../crates/gpui/examples/testing.rs:56:77}}
```

## 在前台任务中等待后台工作 {#await-background-work}

使用 `cx.spawn(...)` 在 GPUI 用来渲染和访问实体的同一前台线程上运行任务。当任务在 `.await` 处挂起时，其他工作可以继续。同步计算和阻塞式 I/O 仍会阻塞该线程。

与普通的 Rust future 不同，GPUI 任务在 spawn 之后立即开始运行。你不需要对返回的 `Task` 调用 `.await` 或轮询来推进它；只有在你需要其结果时才等待它。如何处理 `Task` 决定了工作可以运行多久，[让任务保持存活或取消它们](#task-lifetime) 会对此进行说明。

从 `Context<T>` spawn 时，你的闭包会收到 `this: WeakEntity<T>` 和 `cx: &mut AsyncApp`。弱句柄不会让实体保持存活。请跨 `.await` 持有 `AsyncApp`，而不是借用 `App` 或 `Context<T>`。从 `App` spawn 时，你只会收到 `cx`。如果之后需要访问窗口，请在 `Context<T>` 上使用 `cx.spawn_in(window, ...)`，以获得 `AsyncWindowContext`。

在作用域中引入 `gpui::AppContext` 后，使用 `cx.background_spawn(...)` 在后台执行器上运行工作。future 及其结果都必须是 `Send + 'static`，因此请传递拥有的输入，而不是 UI 借用。同一文件中的模拟网络测试会将客户端克隆到后台任务中，以便在不访问 UI 状态的情况下发送增量：

```rust
{{#include ../../../crates/gpui/examples/testing.rs:455:465}}
```

该任务发送消息后分离。如果你需要其结果，请在前台闭包中等待后台任务，然后调用 `this.update(...)` 应用结果，并调用 `cx.notify()` 安排重绘。如果实体不再存在，弱引用的 update 会返回错误。

## 让任务保持存活或取消它们 {#task-lifetime}

spawn 方法返回 `Task<T>`，即执行器已在运行的工作的句柄。等待它会得到结果。丢弃它会取消工作，但取消只会在 `.await` 点生效：已经在运行的代码会继续执行，直到任务下一次让出执行权，之后任务不会再被恢复。请选择保持它存活多久：

- 当调用者需要知道任务已完成或需要其结果时，等待任务。异步测试会先等待 `load(cx)`，再检查计数。
- 当拥有它的实体应当控制其生命周期时，将其保存在字段中。替换该字段或丢弃实体会丢弃保存的任务。
- 当工作应在没有保存句柄的情况下继续，且你不需要其结果时，调用 `.detach()`。`reload(cx)` 在返回前分离其任务。对于 `Task<Result<T, E>>`，引入 `gpui::TaskExt` 并调用 `.detach_and_log_err(cx)`，前提是记录失败就足够了。若要在 UI 中显示失败，请处理错误并更新视图。

> **注意：** 由于取消要等待 `.await`，后台任务中长时间运行的同步计算即使在你丢弃任务后也会继续完成。取消也不会撤销任务已经产生的副作用。

## 使用定时器等待 {#timers}

使用 `cx.background_executor().timer(duration).await` 进行等待而不会阻塞，即使在前台线程上也是如此。避免在前台线程上使用 `std::thread::sleep`：GPUI 在等待期间无法处理输入或绘制。关于用测试时钟驱动同一定时器，请参阅[测试中的执行器定时器](./testing.md#use-executor-timers)。

[testing]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
