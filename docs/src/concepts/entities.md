---
title: "实体与数据流"
description: "使用 GPUI 实体存储、共享和观察状态。"
---

# 实体与数据流

实体是 GPUI 作为应用中的一个独立部分来管理的 `T` 类型值。它可以是一份文档、一个实现了 `Render` 的视图，或是一个响应其他实体事件的监听器。`Entity<T>` 是该值的句柄：克隆句柄可以让应用的多个部分操作同一个实体。

[所有权示例][ownership] 创建了两个 `Counter` 实体。第一个发出变更；第二个将增量翻倍，并加到自己的计数中。

```rust
{{#include ../../../crates/gpui/examples/ownership_post.rs:24:42}}
```

## 创建实体 {#create-an-entity}

调用 `cx.new` 创建实体，并获取其 `Entity<T>` 句柄。构造函数会收到新实体的 `Context<T>`：即代表该实体运行的代码所使用的[上下文](contexts.md)。它提供 `App` 的全部能力，并增加实体专属操作，例如 `notify`、`emit` 和注册监听器。这里第二个计数器使用自己的上下文订阅第一个计数器的变更，并读取第一个计数器的初始值。

在渲染期间，如果状态属于视图内部的某个元素而不是视图本身（例如下拉菜单是否打开），请使用 `window.use_state(cx, ...)`。你不需要在父视图上增加字段，也不需要单独定义视图类型。它会在首次使用时创建一个实体；后续帧若在同一元素路径和调用点，则返回同一个实体。当该实体通知变更时，GPUI 会重新渲染调用 `use_state` 的视图。对于同一调用点的重复调用（例如列表中的行），请使用 `window.use_keyed_state` 并提供稳定的条目键。元素不再渲染后，窗口会释放其句柄；不过其他强句柄仍可使实体保持存活。

如果你需要在构造实体值之前获得实体 ID，可以用 `cx.reserve_entity` 和 `cx.insert_entity` 将创建拆成两步。

## 读取和更新状态 {#read-and-update-state}

通过 `counter.read(cx)` 并传入 `&App` 来借用 `&Counter`。同一实体可以有多个共享读取。当你拥有 `AppContext` 并希望从读取闭包返回值时，使用 `counter.read_with(cx, |counter, cx| ...)`。

调用 `counter.update(cx, ...)` 来修改状态。在闭包内使用接收到的 `&mut Counter` 和 `&mut Context<Counter>`。不要在更新闭包运行期间通过句柄读取或更新同一实体：更新拥有独占访问权，因此在闭包内经由句柄重入会发生 panic。即使先经过另一个实体再回到第一个实体，这一点仍然适用。

当闭包还需要 `Window` 时，配合视觉上下文使用 `counter.update_in(cx, ...)`。若要替换整个值并通知观察者，请使用 `counter.write(cx, value)`。

## 用 `WeakEntity` 打破引用循环 {#weak-entity}

当引用不应让目标保持存活时（例如子实体指回父实体），使用 `entity.downgrade()`。克隆 `Entity<T>` 会创建另一个强句柄，而不是复制状态。如果两个实体互相持有强句柄，那么即使应用的其他部分都丢弃了它们的句柄，两者仍会保持存活。

调用 `WeakEntity<T>::upgrade()` 获取强句柄；如果实体已不存在，则返回 `None`。你也可以在弱句柄上调用 `update` 或 `read_with`，并在实体不再存在时处理错误。

## 监听另一个实体 {#observe-state-changes}

订阅是当某个实体发生某件事时，GPUI 代表一个实体运行的回调。请在监听实体的上下文上注册它：当另一个实体调用 `notify` 时，`cx.observe` 会运行回调；当另一个实体发出事件时，`cx.subscribe` 会运行回调。这两个调用都不会内联执行回调：GPUI 会在最外层应用更新结束后投递这些效果，并将监听者自己的状态和上下文传给回调。

两个方法都返回一个 `Subscription` 句柄。句柄存在期间，回调保持注册；丢弃句柄会注销回调。调用 `.detach()` 会放弃句柄但不注销，因此回调会一直存在，直到两个实体都不再存活。[选择订阅生命周期](#keep-subscriptions-alive) 说明了该选用哪一种方式。

### 观察状态变化 {#notifications}

当状态变化影响渲染或需要通知观察者时，调用 `cx.notify()`。GPUI 会在处理更新时使依赖该实体的渲染失效，并运行通过 `cx.observe` 注册的回调。`update` 内部的状态修改不会自动调用 `notify`。

当监听者需要读取最新状态，而不是接收描述每次变化的载荷时，使用 `cx.observe`。

### 发送类型化事件 {#send-typed-events}

当监听者需要知道发生了什么，而不仅仅是状态发生了变化时，使用事件。在发出事件的类型上实现 `EventEmitter<Event>`，在其更新中调用 `cx.emit(event)`，并通过 `cx.subscribe` 注册监听者。在本例中，`Counter` 实现了 `EventEmitter<Change>`，并发出一个 `increment` 为 `2` 的 `Change`。GPUI 会在更新闭包结束后投递事件，因此执行断言时订阅者的计数已经是 `4`。

发出事件不会替代 `cx.notify()`。这两个调用面向不同的监听者：实体的观察者和事件类型的订阅者。

### 选择订阅生命周期 {#keep-subscriptions-alive}

如果监听者需要在两个实体都存活期间一直响应，就像所有权示例那样分离订阅。分离不会让任一实体保持存活：释放发出者会移除其监听者，而被释放的订阅者无法再接收回调。

当你需要控制何时停止时（例如视图切换到了另一个文档），将 `Subscription` 保存在字段中。丢弃句柄会注销回调。[测试示例][testing] 展示了如何将其保存在 `_subscription` 中。

[ownership]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/ownership_post.rs
[testing]: https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/testing.rs
