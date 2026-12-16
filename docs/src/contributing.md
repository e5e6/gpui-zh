---
title: 为 GPUI 做贡献
description: 报告问题并预览对 GPUI 本书的修改。
---

# 为 GPUI 做贡献

在 [GPUI issue 跟踪器](https://github.com/zed-industries/gpui/issues)中报告 bug。请包含复现步骤、预期结果和实际结果。要提出框架变更，请遵循[贡献指南](https://github.com/zed-industries/gpui/blob/main/CONTRIBUTING.md)。

## 修改本书 {#change-the-book}

在编辑 `docs/src/` 中的章节前，请阅读[写作指南](https://github.com/zed-industries/gpui/blob/main/docs/AGENTS.md)。章节引用 `crates/gpui/examples/` 中的框架示例。快速开始的两个独立程序直接在 `docs/src/quick-start.md` 中编辑。

按照[文档设置说明](https://github.com/zed-industries/gpui/blob/main/docs/README.md)操作，然后从仓库根目录预览修改：

```sh
cd website
pnpm install --frozen-lockfile
pnpm dev
```

在 Astro 输出的 URL 中打开 `/docs/`。如果编辑了 Rust 示例，请重启开发服务器以刷新摘录。

在预览中检查章节并访问其链接。从仓库根目录检查 Markdown 格式：

```sh
cd docs
npx prettier --check src/
```
