use std::path::PathBuf;

#[derive(Debug, serde::Deserialize)]
pub(crate) struct Metadata {
    pub(crate) mdbook: Mdbook,
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct Mdbook {
    pub(crate) targets: Vec<String>,
}

pub(crate) fn get_targets() -> anyhow::Result<Vec<PathBuf>> {
    let metadata = cargo_metadata::MetadataCommand::new().no_deps().exec()?;
    let crate_packs = metadata.workspace_packages();
    let mut targets: Vec<PathBuf> = crate_packs
        .iter()
        .filter_map(|package| {
            let toml_path = package
                .manifest_path
                .clone()
                .parent()
                .unwrap()
                .to_path_buf();
            if package.metadata.is_null() {
                return None;
            }
            let metadata: Metadata = serde_json::from_value(package.metadata.clone()).unwrap();
            Some(
                metadata
                    .mdbook
                    .targets
                    .iter()
                    .map(|target| toml_path.join(target).canonicalize().unwrap())
                    .collect::<Vec<_>>(),
            )
        })
        .flatten()
        .collect::<Vec<_>>();
    if !metadata.workspace_metadata.is_null() {
        let toml_path = metadata.workspace_root.to_path_buf();
        targets.append(
            &mut serde_json::from_value::<Metadata>(metadata.workspace_metadata)?
                .mdbook
                .targets
                .iter()
                .map(|target| toml_path.join(target).canonicalize().unwrap())
                .collect::<Vec<_>>(),
        );
    }

    anyhow::Ok(targets)
}
