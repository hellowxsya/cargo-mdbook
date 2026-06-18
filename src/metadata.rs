use anyhow::Context;

#[derive(Debug, serde::Deserialize)]
pub(crate) struct Metadata {
    pub(crate) mdbook: Mdbook,
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct Mdbook {
    pub(crate) members: Vec<String>,
}

pub(crate) fn get_metadata() -> anyhow::Result<Metadata> {
    let cmd = cargo_metadata::MetadataCommand::new().exec()?;
    let root_package = cmd.root_package().context("Faild to get root package")?;
    let metadata: Metadata = serde_json::from_value(root_package.metadata.clone())?;
    Ok(metadata)
}
