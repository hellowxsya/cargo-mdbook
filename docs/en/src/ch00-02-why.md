# Why use this tool instead of using `mdbook` directly?

If you have a large number of `mdbook` projects, using this tool can help you manage them more easily.
You can write metadata in a `mdbook.toml` file and use this tool to build your book.
Like this config (optional):
```toml
[package.metadata.mdbook]
targets = [
    "docs/en",
    "docs/zh_cn"
]
```
```toml
[workspace.metadata.mdbook]
targets = [
    "docs/en",
    "docs/zh_cn"
]
```
Then, use this command to build your book:
```shell
cargo mdbook build
```
