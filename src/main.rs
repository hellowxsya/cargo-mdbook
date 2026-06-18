use std::{os::unix::process::CommandExt, process::Child};

mod metadata;

/// cargo-mdbook - A tool for building and testing mdbook books in cargo
///
/// Path of books will be read from `Cargo.toml` like this:
/// ```toml
/// [package.metadata.mdbook]
/// members = [
///     "docs/en",
///     "docs/zh_cn"
/// ]
/// ```
/// After that, `mdbook` will be run on each target with the given command.
/// You can use `cargo build`, `cargo test`, `cargo clean`, `cargo watch`, and `cargo serve`.
#[derive(Clone, Debug, bpaf::Bpaf)]
#[bpaf(options, version)]
enum Cli {
    /// Builds book(s) from its markdown files
    #[bpaf(command("build"))]
    Build,
    /// Tests that book(s)'s Rust code samples compile
    #[bpaf(command("test"))]
    Test,
    /// Deletes built book(s)
    #[bpaf(command("clean"))]
    Clean,
    /// Watches book(s)'s files and rebuilds it on changes
    #[bpaf(command("watch"))]
    Watch,
    /// Serves book(s), and rebuilds it on changes
    #[bpaf(command("serve"))]
    Serve,
}
fn make_cli(cmd: &str, target: &String) -> anyhow::Result<Child> {
    let process = std::process::Command::new("mdbook")
        .arg(&cmd)
        .arg(target)
        .stdout(std::process::Stdio::null())
        .process_group(0)
        .spawn()?;
    Ok(process)
}
fn run_cmd(cmd: &str, targets: &[String]) -> anyhow::Result<()> {
    let mut children = Vec::new();
    for target in targets {
        children.push(make_cli(cmd, target)?);
    }
    for mut child in children {
        child.wait()?;
    }
    Ok(())
}
fn main() -> anyhow::Result<()> {
    // Get the target from cargo metadata
    let metadata = metadata::get_metadata()?;
    let targets = metadata.mdbook.members;
    let cmd = cli().run();

    // Convert the command to a string
    let cmd: &str = match cmd {
        Cli::Build => "build",
        Cli::Test => "test",
        Cli::Clean => "clean",
        Cli::Watch => "watch",
        Cli::Serve => "serve",
    };
    // Run the command on each target
    run_cmd(cmd, &targets)?;
    Ok(())
}
