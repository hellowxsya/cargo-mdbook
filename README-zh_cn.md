<div align="center">

# cargo-mdbook
**在 cargo 中内置 mdbook 的工具**

[![版本号](https://img.shields.io/crates/v/cargo-mdbook)](https://crates.io/crates/cargo-mdbook)
[![下载量](https://img.shields.io/crates/d/cargo-mdbook)](https://crates.io/crates/cargo-mdbook)
[![许可证](https://img.shields.io/crates/l/cargo-mdbook)](https://codeberg.org/hello_wxs/cargo-mdbook/src/branch/main/LICENSE.md)
[![作者](https://img.shields.io/badge/author-hello_wxs-white.svg)](https://codeberg.org/hello_wxs)

[en](README.md) | [简体中文](README-zh_cn.md)
</div>

使用这个工具，你可以在你的 cargo 项目中使用 `mdbook`。
> 注意：
>
> 在使用此工具之前，请确保你已经安装了 `mdbook`。
> 如果你还没有安装 `mdbook`，可以通过以下命令安装：
> ```shell
> cargo install mdbook
> ```

# 为什么使用这个工具而不是直接使用 `mdbook`？

如果你有大量的 `mdbook` 项目，使用这个工具可以帮你更轻松地管理它们。
你可以在 `Cargo.toml` 中编写元数据，并使用此工具来构建你的书籍。
例如以下配置：
```toml
[package.metadata.mdbook]
members = [
    "docs/en",
    "docs/zh_cn"
]
```
然后，使用这个命令来构建你的书籍：
```shell
cargo mdbook build
```

# 使用方法
```txt
cargo-mdbook - 一个在 cargo 中构建和测试 mdbook 书籍的工具

用法: cargo-mdbook COMMAND ...

可用选项:
    -h, --help     打印帮助信息
    -V, --version  打印版本信息

可用命令:
    build          从 markdown 文件构建书籍
    test           测试书籍中的 Rust 代码示例是否能编译通过
    clean          删除已构建的书籍
    watch          监听书籍文件并在更改时重新构建
    serve          提供书籍服务，并在更改时重新构建
```
