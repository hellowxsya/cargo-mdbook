#[derive(Debug, serde::Deserialize)]
pub(crate) struct Metadata {
    pub(crate) mdbook: Mdbook,
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct Mdbook {
    pub(crate) targets: Vec<String>,
}

pub(crate) fn get_targets() -> anyhow::Result<Vec<String>> {
    let metadata = cargo_metadata::MetadataCommand::new().no_deps().exec()?;
    let crate_packs = metadata.workspace_packages();
    let mut targets = crate_packs
        .iter()
        .filter_map(|package| {
            serde_json::from_value::<Metadata>(package.metadata.clone())
                .ok()
                .map(|meta| meta.mdbook.targets)
        })
        .collect::<Vec<Vec<String>>>()
        .concat();
    if !metadata.workspace_metadata.is_null() {
        targets.append(
            &mut serde_json::from_value::<Metadata>(metadata.workspace_metadata)?
                .mdbook
                .targets,
        );
    }

    anyhow::Ok(targets)
}
