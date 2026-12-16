---
title: 版本与发布
description: 选择兼容的 GPUI crate，并检查破坏性变更。
---

# 版本与发布

升级之前，请检查发布说明中是否包含应用所用 API 的变更。GPUI 尚未到 1.0，因此发布版本可能引入破坏性变更。在 [docs.rs](https://docs.rs/gpui) 上查阅 API 时，请选择与 `Cargo.lock` 中一致的版本。该链接默认打开最新发布版本。

## 解读版本号 {#version-numbers}

Cargo 版本分为三部分：主版本号、次版本号和修订号。在 1.0 之前，Cargo 将不同的非零次版本视为不兼容。例如，`Cargo.toml` 中的 `0.2` 允许 `0.2.x` 修订版本，但不允许 `0.3.0`。

## 升级桌面应用 {#upgrade}

`gpui` 定义了 `App` 和 `Window` 等类型；`gpui_platform` 返回为你的操作系统构建的应用程序。请使用该版本指定的配对，一起升级这些依赖。混用不兼容的 `gpui` 副本可能导致同一构建中出现两个名为 `App` 的不同 Rust 类型。使用 `cargo tree -d` 检查是否存在重复版本。

## 查找发布版本 {#releases}

查看
[GPUI 仓库的 releases](https://github.com/zed-industries/gpui/releases)
以获取发布说明，并在 [crates.io](https://crates.io/crates/gpui/versions) 查看已发布版本。要了解下一个版本将包含什么，请阅读
[`RELEASE_NOTES.md`](https://github.com/zed-industries/gpui/blob/main/RELEASE_NOTES.md) 的 **Unreleased** 部分。更新锁文件后，在你会发布的每个平台上构建并运行应用。
