# 为什么使用这个工具而不是直接使用 `mdbook`？

如果你有大量的 `mdbook` 项目，使用这个工具可以帮你更轻松地管理它们。
你可以在 `Cargo.toml` 中编写元数据，并使用此工具来构建你的书籍。
例如以下配置(按需写)：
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
然后，使用这个命令来构建你的书籍：
```shell
cargo mdbook build
```
