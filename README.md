<div align="center">

# cargo-mdbook
**A tool for build-in mdbook in cargo**

[![LICENSE: MIT or APACHE](https://img.shields.io/badge/License%20MIT%20or%20APACHE-blue.svg)](LICENSE.md)
[![VERSION: 0.1.0](https://img.shields.io/badge/version-0.1.0-fedcba.svg)]()
[![AUTHOR: hello_wxs](https://img.shields.io/badge/author-hello_wxs-white.svg)]()

[en](README.md) | [简体中文](README-zh_cn.md)
</div>

With this tool, you can use `mdbook` in your cargo projects.
> Notes:
>
> Before using this tool, make sure you have `mdbook` installed.
> If you don't have `mdbook` installed, you can install it by using this:
> ```shell
> cargo install mdbook
> ```

## Why use this tool instead of using `mdbook` directly?

First, if you have a large number of `mdbook` projects, using this tool can help you manage them more easily.
You can write metadata in a `mdbook.toml` file and use this tool to build your book.
Like this config:
```toml
[package.metadata.mdbook]
members = [
    "docs/en",
    "docs/zh_cn"
]
```
Then, use this command to build your book:
```shell
cargo mdbook build
```

## Usage
```txt
cargo-mdbook - A tool for building and testing mdbook books in cargo

Usage: cargo-mdbook COMMAND ...

Available options:
    -h, --help     Prints help information
    -V, --version  Prints version information

Available commands:
    build          Builds book(s) from its markdown files
    test           Tests that book(s)'s Rust code samples compile
    clean          Deletes built book(s)
    watch          Watches book(s)'s files and rebuilds it on changes
    serve          Serves book(s), and rebuilds it on changes
```
