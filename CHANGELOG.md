# Changelog

## [0.1.0] - 2026-06-18

### Added
- first release!
- implement CLI in src/main.rs with build, test, clean, watch, and serve subcommands
- provide English and Chinese documentation under docs/en and docs/zh_cn
- add dual MIT/Apache-2.0 license and bilingual README files

## [0.1.1] - 2026-06-18

### Fixed
- fixed command serde problem

## [0.2.0] - 2026-06-20

### Added
- add workspace support

### Changed
- change `package.metadata.mdbook.members` to `package.metadata.mdbook.targets`

## [0.2.1] - 2026-06-20

### Added
- release build optimization

### Fixed
- README.md

## [0.3.0] - 2026-07-02

### Changed
- use cross-platform subcommand for commands instead of unix only

### Fixed
- use relative paths for `target` in `Cargo.toml`
