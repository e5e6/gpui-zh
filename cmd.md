```
git remote add upstream https://github.com/zed-industries/gpui.git
git config --global rerere.enabled true
git fetch upstream --tags
git rebase --onto v2.0.0 v1.0.0 zh
git push origin zh --force-with-lease
```

```
docker run --rm -v "%CD%:/work" -w /work/website node:22.23.4-bookworm bash -lc "npm i -g pnpm@10.12.1 && pnpm install --frozen-lockfile && pnpm build && rm -rf /work/html/docs && rm -rf dist/pagefind && rm dist/index.html && rm dist/og.png && mv dist /work/html/docs"

docker run --rm -p 8080:80 -v "%CD%\html\docs:/usr/share/nginx/html:ro" nginx:alpine
```

```
cargo doc --no-deps
move target/doc html/api
```

```
git push --force-with-lease

git fetch origin
git reset --hard origin/zh
```
