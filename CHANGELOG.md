# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.6.0](https://github.com/oxibus/automotive_diag/compare/v0.5.0...v0.6.0) - 2026-12-20

### Added

- *(uds)* [**breaking**] define DataIdentifier and DataIdentifierWord per ISO 14229-1 edition ([#142](https://github.com/oxibus/automotive_diag/pull/142))
- *(doip)* add ISO 13400-2:2025 transport protocol status and TargetBusy NACK ([#139](https://github.com/oxibus/automotive_diag/pull/139))
- *(doip)* add header/payload length constants, clarify activation code docs ([#137](https://github.com/oxibus/automotive_diag/pull/137))
- *(uds)* add RoutineIdentifier and OnTimerInterrupt event type ([#134](https://github.com/oxibus/automotive_diag/pull/134))
- *(kwp2000)* add missing SIDs and NRCs, fix docs ([#135](https://github.com/oxibus/automotive_diag/pull/135))

### Fixed

- *(obd2)* [**breaking**] correct DataPid 0x63-0x68, add PIDs 0x69-0xC8, update docs ([#136](https://github.com/oxibus/automotive_diag/pull/136))

### Other

- widen dependency ranges to tested minimums ([#140](https://github.com/oxibus/automotive_diag/pull/140))

## [0.5.0](https://github.com/oxibus/automotive_diag/compare/v0.4.0...v0.5.0) - 2026-12-19

### Added

- *(uds)* add SID range classification per ISO 14229-1 edition ([#121](https://github.com/oxibus/automotive_diag/pull/121))
- *(uds)* add deprecated aliases for types renamed since 0.1.x ([#131](https://github.com/oxibus/automotive_diag/pull/131))
- *(uds)* [**breaking**] add range types for DTC record numbers, event window time, security access, DTC setting and link control ([#122](https://github.com/oxibus/automotive_diag/pull/122))

### Other

- fix a few kwp docs ([#133](https://github.com/oxibus/automotive_diag/pull/133))
- [**breaking**] use ISO names and Rust casing; split `UdsCommand` into `UdsServiceRequest`/`UdsServiceResponse` ([#124](https://github.com/oxibus/automotive_diag/pull/124))
- [**breaking**] move UDS edition modules to the crate root as `uds2006`, `uds2013`, `uds2020` ([#128](https://github.com/oxibus/automotive_diag/pull/128))

## [0.4.0](https://github.com/oxibus/automotive_diag/compare/v0.3.0...v0.4.0) - 2026-12-17

### Added

- *(uds)* add memory and data format identifier types ([#120](https://github.com/oxibus/automotive_diag/pull/120))
- *(uds)* [**breaking**] separate types per ISO 14229-1 edition ([#126](https://github.com/oxibus/automotive_diag/pull/126))
- *(doip)* add logical address ranges and DoIP constants ([#119](https://github.com/oxibus/automotive_diag/pull/119))

### Fixed

- correct enum docs and unit symbols ([#127](https://github.com/oxibus/automotive_diag/pull/127))

### Other

- make `else` the last `range_enum!` variant ([#125](https://github.com/oxibus/automotive_diag/pull/125))

## [0.3.0](https://github.com/oxibus/automotive_diag/compare/v0.2.1...v0.3.0) - 2026-12-16

### Added

- [**breaking**] make values with standard ranges into range enums ([#112](https://github.com/oxibus/automotive_diag/pull/112))
- *(uds)* derive defmt::Format for ScalingExtension ([#114](https://github.com/oxibus/automotive_diag/pull/114))
- [**breaking**] store u16 DataIdentifier and PayloadType enums in a single byte ([#115](https://github.com/oxibus/automotive_diag/pull/115))

### Other

- Restructure README intro and usage for readability ([#118](https://github.com/oxibus/automotive_diag/pull/118))
- *(uds)* expand ResponseOnEventType variant docs ([#117](https://github.com/oxibus/automotive_diag/pull/117))

## [0.2.1](https://github.com/oxibus/automotive_diag/compare/v0.2.0...v0.2.1) - 2026-12-15

### Added

- *(uds)* add UdsCommand::from_positive_response_sid ([#108](https://github.com/oxibus/automotive_diag/pull/108))
- *(uds)* add DataIdentifier, DataIdentifierWord, WordWrapper and PayloadTypeWord ([#109](https://github.com/oxibus/automotive_diag/pull/109))
- *(uds)* add link control modes, scaling formula and unit identifiers, DTC groups ([#110](https://github.com/oxibus/automotive_diag/pull/110))
- *(doip)* add ProtocolVersion::DefaultValue (0xFF), build doip/defmt for no_std ([#106](https://github.com/oxibus/automotive_diag/pull/106))

### Fixed

- *(defmt)* don't call derived Format::format when formatting ByteWrapper::Standard ([#111](https://github.com/oxibus/automotive_diag/pull/111))

## [0.2.0](https://github.com/oxibus/automotive_diag/compare/v0.1.29...v0.2.0) - 2026-12-14

### Added

- *(uds)* add UdsCommand::has_sub_function() and SubFunctionByte ([#105](https://github.com/oxibus/automotive_diag/pull/105))
- *(uds)* add ResponseOnEventSubFunction decoded sub-function byte ([#104](https://github.com/oxibus/automotive_diag/pull/104))
- [**breaking**] mark protocol enums #[non_exhaustive] ([#103](https://github.com/oxibus/automotive_diag/pull/103))
- *(uds)* add missing ISO 14229-1 NRCs, DTC sub-fns, DTC masks, SID 0x83 ([#102](https://github.com/oxibus/automotive_diag/pull/102))

### Removed

- [**breaking**] remove the deprecated `with-uds`, `with-kwp2000` and `with-obd2` feature aliases. Use the `uds`, `kwp2000` and `obd2` features instead ([#102](https://github.com/oxibus/automotive_diag/pull/102))

### Other

- *(deps)* update pyo3 requirement from 0.29.2 to 0.30.1 in the all-cargo-version-updates group across 1 directory ([#100](https://github.com/oxibus/automotive_diag/pull/100))
- *(deps)* [**breaking**] bump bin-proto to 1.x and refresh CI/justfile hygiene ([#99](https://github.com/oxibus/automotive_diag/pull/99))

## [0.1.29](https://github.com/oxibus/automotive_diag/compare/v0.1.28...v0.1.29) - 2026-08-19

### Fixed

- *(doip)* [**breaking**] correct ActivationType::CentralSecurity to 0xE0 per ISO 13400-2 ([#94](https://github.com/oxibus/automotive_diag/pull/94))

### Other

- [pre-commit.ci] pre-commit autoupdate ([#91](https://github.com/oxibus/automotive_diag/pull/91))
- *(deps)* bump the all-actions-version-updates group across 1 directory with 2 updates ([#93](https://github.com/oxibus/automotive_diag/pull/93))
- update pyo3 and allow multiple ver due to syn ([#95](https://github.com/oxibus/automotive_diag/pull/95))

## [0.1.28](https://github.com/oxibus/automotive_diag/compare/v0.1.27...v0.1.28) - 2026-04-15

### Added

- add several new UDS enums ([#85](https://github.com/oxibus/automotive_diag/pull/85))
- add UDS `AuthenticationSubFunction` enum  ([#84](https://github.com/oxibus/automotive_diag/pull/84))

### Other

- *(deps)* bump dependabot/fetch-metadata from 2 to 3 in the all-actions-version-updates group ([#83](https://github.com/oxibus/automotive_diag/pull/83))
- use only first doc str for Display impl ([#86](https://github.com/oxibus/automotive_diag/pull/86))
- *(deps)* bump codecov/codecov-action from 5 to 6 in the all-actions-version-updates group ([#82](https://github.com/oxibus/automotive_diag/pull/82))
- *(deps)* bump the all-cargo-version-updates group across 1 directory with 2 updates ([#76](https://github.com/oxibus/automotive_diag/pull/76))
- [pre-commit.ci] pre-commit autoupdate ([#78](https://github.com/oxibus/automotive_diag/pull/78))

## [0.1.27](https://github.com/oxibus/automotive_diag/compare/v0.1.26...v0.1.27) - 2026-03-10

### Other

- Add bin-proto support ([#77](https://github.com/oxibus/automotive_diag/pull/77))
- add license checker to deny, format toml ([#79](https://github.com/oxibus/automotive_diag/pull/79))
- add license checker to deny/CI ([#74](https://github.com/oxibus/automotive_diag/pull/74))
- [pre-commit.ci] pre-commit autoupdate ([#73](https://github.com/oxibus/automotive_diag/pull/73))
- minor justfile fixes ([#72](https://github.com/oxibus/automotive_diag/pull/72))
- optimize msrv in the justfile ([#71](https://github.com/oxibus/automotive_diag/pull/71))
- add .editorconfig ([#69](https://github.com/oxibus/automotive_diag/pull/69))

## [0.1.26](https://github.com/oxibus/automotive_diag/compare/v0.1.25...v0.1.26) - 2025-12-12

### Other

All part of ([#67](https://github.com/oxibus/automotive_diag/pull/67)):
- include `doip` feature as part of the default
- minor cleanup of the justfile recipes
- bump pyo3 dep version
- bump MSRV to 1.74

## [0.1.25](https://github.com/oxibus/automotive_diag/compare/v0.1.24...v0.1.25) - 2025-10-10

### Other

- upgrade to pyo3 0.26 ([#63](https://github.com/oxibus/automotive_diag/pull/63))

## [0.1.24](https://github.com/oxibus/automotive_diag/compare/v0.1.23...v0.1.24) - 2025-10-01

### Other

- revert to RELEASE_PLZ_TOKEN ([#61](https://github.com/oxibus/automotive_diag/pull/61))
- use github tokens in release ([#59](https://github.com/oxibus/automotive_diag/pull/59))

## [0.1.23](https://github.com/nyurik/automotive_diag/compare/v0.1.22...v0.1.23) - 2025-09-19

### Other

- migrate this project to [OxiBUS](https://github.com/oxibus) GitHub organization
- minor CI cleanups and improvements

## [0.1.22](https://github.com/oxibus/automotive_diag/compare/v0.1.21...v0.1.22) - 2025-08-16

### Other

- Bump actions/checkout from 4 to 5 in the all-actions-version-updates group ([#53](https://github.com/oxibus/automotive_diag/pull/53))
- [pre-commit.ci] pre-commit autoupdate ([#52](https://github.com/oxibus/automotive_diag/pull/52))
- *(ci)* format Cargo.toml ([#51](https://github.com/oxibus/automotive_diag/pull/51))

## [0.1.21](https://github.com/oxibus/automotive_diag/compare/v0.1.20...v0.1.21) - 2025-06-12

### Fixed

- ensure 2-digit hex formatting ([#50](https://github.com/oxibus/automotive_diag/pull/50)), reported by @ColinFinck ([#49](https://github.com/oxibus/automotive_diag/issues/49))

### Other

- use release-plz token in dependabot ci

## [0.1.20](https://github.com/oxibus/automotive_diag/compare/v0.1.19...v0.1.20) - 2025-06-08

### Other

- remove default ci perms
- update deps on release

## [0.1.19](https://github.com/oxibus/automotive_diag/compare/v0.1.18...v0.1.19) - 2025-06-08

### Other

- improve release-plz CI process

## [0.1.18](https://github.com/oxibus/automotive_diag/compare/v0.1.17...v0.1.18) - 2025-06-06

- refactored CI, enabled release automation
