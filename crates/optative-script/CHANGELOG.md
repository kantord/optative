# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.17](https://github.com/kantord/optative/compare/optative-script-v0.0.16...optative-script-v0.0.17) - 2027-01-01

### Fixed

- ship the license files in every published crate and check licenses in CI ([#188](https://github.com/kantord/optative/pull/188))

## [0.0.16](https://github.com/kantord/optative/compare/optative-script-v0.0.15...optative-script-v0.0.16) - 2026-12-30

### Added

- *(script)* let a content mapper produce plain JavaScript ([#185](https://github.com/kantord/optative/pull/185))
- type check .op.mdx files without installing TypeScript ([#184](https://github.com/kantord/optative/pull/184))

## [0.0.15](https://github.com/kantord/optative/compare/optative-script-v0.0.14...optative-script-v0.0.15) - 2026-12-29

### Fixed

- *(deps)* update oxc to 0.165.0 ([#168](https://github.com/kantord/optative/pull/168))

## [0.0.14](https://github.com/kantord/optative/compare/optative-script-v0.0.13...optative-script-v0.0.14) - 2026-12-09

### Fixed

- *(deps)* update rust crate rquickjs to 0.15 ([#156](https://github.com/kantord/optative/pull/156))
- *(deps)* update oxc to 0.162.0 ([#128](https://github.com/kantord/optative/pull/128))

## [0.0.13](https://github.com/kantord/optative/compare/optative-script-v0.0.12...optative-script-v0.0.13) - 2026-10-03

### Fixed

- *(deps)* update oxc to 0.152.0 ([#118](https://github.com/kantord/optative/pull/118))
- *(deps)* update rust crate rquickjs to 0.14 ([#121](https://github.com/kantord/optative/pull/121))

## [0.0.12](https://github.com/kantord/optative/compare/optative-script-v0.0.11...optative-script-v0.0.12) - 2026-09-13

### Fixed

- *(deps)* update oxc to 0.149.0 ([#105](https://github.com/kantord/optative/pull/105))
- *(deps)* update rust crate rquickjs to 0.13 ([#114](https://github.com/kantord/optative/pull/114))
- *(deps)* update oxc to 0.147.0 ([#101](https://github.com/kantord/optative/pull/101))

## [0.0.11](https://github.com/kantord/optative/compare/optative-script-v0.0.10...optative-script-v0.0.11) - 2026-08-22

### Fixed

- *(deps)* update oxc to 0.146.0 ([#91](https://github.com/kantord/optative/pull/91))

## [0.0.10](https://github.com/kantord/optative/compare/optative-script-v0.0.9...optative-script-v0.0.10) - 2026-08-20

### Added

- allow using reconciler builtins from optative-script ([#93](https://github.com/kantord/optative/pull/93))

## [0.0.9](https://github.com/kantord/optative/compare/optative-script-v0.0.8...optative-script-v0.0.9) - 2026-08-08

### Fixed

- *(deps)* update oxc to 0.143.0 ([#86](https://github.com/kantord/optative/pull/86))

### Other

- update several dependencies ([#88](https://github.com/kantord/optative/pull/88))

## [0.0.8](https://github.com/kantord/optative/compare/optative-script-v0.0.7...optative-script-v0.0.8) - 2026-07-23

### Added

- *(optative-script)* support custom reconciler backends ([#53](https://github.com/kantord/optative/pull/53))

## [0.0.7](https://github.com/kantord/optative/compare/optative-script-v0.0.6...optative-script-v0.0.7) - 2026-07-23

### Added

- add run_script_with_source and run_script_with_source_and_loader ([#46](https://github.com/kantord/optative/pull/46))

## [0.0.6](https://github.com/kantord/optative/compare/optative-script-v0.0.5...optative-script-v0.0.6) - 2026-07-19

### Added

- add --limit flag ([#42](https://github.com/kantord/optative/pull/42))

## [0.0.5](https://github.com/kantord/optative/compare/optative-script-v0.0.4...optative-script-v0.0.5) - 2026-07-19

### Added

- surface JS error messages properly ([#33](https://github.com/kantord/optative/pull/33))

### Other

- *(optative-script)* reconcile_kind uses optative::OptativeSet ([#37](https://github.com/kantord/optative/pull/37))

## [0.0.4](https://github.com/kantord/optative/compare/optative-script-v0.0.3...optative-script-v0.0.4) - 2026-07-17

### Added

- *(optative-script)* export build_runtime ([#30](https://github.com/kantord/optative/pull/30))

## [0.0.3](https://github.com/kantord/optative/compare/optative-script-v0.0.2...optative-script-v0.0.3) - 2026-07-16

### Added

- evalute jsx eagerly ([#28](https://github.com/kantord/optative/pull/28))

## [0.0.2](https://github.com/kantord/optative/compare/optative-script-v0.0.1...optative-script-v0.0.2) - 2026-07-15

### Added

- *(optative-script)* make module resolver/loader pluggable ([#26](https://github.com/kantord/optative/pull/26))
- *(optative-script)* move h() JSX dispatch into the shared runtime ([#25](https://github.com/kantord/optative/pull/25))

### Other

- *(optative-script)* bump oxc_* to 0.140.0 / oxc_resolver to 11.24.2 ([#27](https://github.com/kantord/optative/pull/27))
