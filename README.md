# Automotive diagnostics in Rust

[![GitHub repo](https://img.shields.io/badge/github-oxibus/automotive_diag-8da0cb?logo=github)](https://github.com/oxibus/automotive_diag)
[![crates.io version](https://img.shields.io/crates/v/automotive_diag)](https://crates.io/crates/automotive_diag)
[![crate usage](https://img.shields.io/crates/d/automotive_diag)](https://crates.io/crates/automotive_diag)
[![docs.rs status](https://img.shields.io/docsrs/automotive_diag)](https://docs.rs/automotive_diag)
[![crates.io license](https://img.shields.io/crates/l/automotive_diag)](https://github.com/oxibus/automotive_diag/blob/main/LICENSE-APACHE)
[![CI build status](https://github.com/oxibus/automotive_diag/actions/workflows/ci.yml/badge.svg)](https://github.com/oxibus/automotive_diag/actions)
[![Codecov](https://img.shields.io/codecov/c/github/oxibus/automotive_diag)](https://app.codecov.io/gh/oxibus/automotive_diag)

Low-level `no_std` structs and enums for road-vehicle diagnostic protocols:

* [UDS](https://en.wikipedia.org/wiki/Unified_Diagnostic_Services) – Unified Diagnostic Services (ISO 14229-1, editions 2006, 2013 and 2020)
* [KWP2000](https://en.wikipedia.org/wiki/Keyword_Protocol_2000) – Keyword Protocol 2000 (ISO 14230)
* [OBD-II](https://en.wikipedia.org/wiki/On-board_diagnostics) – On-board diagnostics (SAE J1979 / ISO 15031-5)
* [DoIP](https://automotivevehicletesting.com/vehicle-diagnostics/doip/) – Diagnostics over IP (ISO 13400)

Optional features: `bin-proto`, `defmt`, `serde`, and `pyo3` (see `Cargo.toml`).
The `bin-proto` feature requires Rust 1.100 or newer; all other features support the crate's MSRV (`rust-version` in `Cargo.toml`).

Most common commands and responses are implemented and documented.
If something is missing, please open an issue or, better, a pull request.
The long-term goal is to provide all core message definitions and (de-)serialization for both `no_std` and `std`.

## Usage

### Example

```rust
use automotive_diag::ByteWrapper::{Extended, Standard};
use automotive_diag::uds2020::UdsServiceRequest::{DiagnosticSessionControl, EcuReset};
use automotive_diag::uds2020::UdsServiceRequestByte;

/// Handle a single command byte on the ECU side
fn handle_cmd_byte(cmd: u8) {
    match UdsServiceRequestByte::from(cmd) {
        Standard(DiagnosticSessionControl) => {
            // handle_diag_session()
        }
        Standard(EcuReset) => {
            // handle_ecu_reset()
        }
        Extended(0x42) => {
            // handle_custom_cmd_42()
        }
        _ => {
            // handle all other commands
        }
    }
}
```

`UdsServiceResponse` holds the positive response SID (request SID | `0x40`) of each service.

```rust
use automotive_diag::uds2020::{UdsServiceRequest, UdsServiceResponse};

let resp = UdsServiceRequest::EcuReset.response();
assert_eq!(resp, UdsServiceResponse::EcuReset);
assert_eq!(u8::from(resp), 0x51);
assert_eq!(UdsServiceResponse::from_repr(0x51), Some(resp));
assert_eq!(resp.request(), UdsServiceRequest::EcuReset);
```

### Converting to and from numbers

Every value is a Rust `enum` that converts to and from its numeric value:

| Direction        | Call                                        |
|------------------|---------------------------------------------|
| number → enum    | `T::from_repr(u8)`                          |
| enum → number    | `u8::from(value)` or `value.to_repr()` (`const fn`) |

`uds2020::DataIdentifier` (and the other editions), `uds::RoutineIdentifier` and `doip::PayloadType` are single-value structs rather than enums.
Their variants are associated constants (e.g. `DataIdentifier::Vin`), so `as u16` does not work:
use `to_repr()` or `u16::from(value)` instead.

### Non-standard and ranged values

Many enums have a matching `...Byte` type, an alias of `ByteWrapper<T>`, with two variants:

* `Standard(T)` – a value defined by the standard
* `Extended(u8)` – any other (e.g. manufacturer-specific) value

Some types instead map each value to either `Standard(T)` or a range defined by the standard.
Each range variant holds a type that can only be created from a value inside that range.
Examples: `doip::PayloadTypeWord`, `uds::DtcGroup`, `uds::FormulaIdentifierByte`, `uds::FunctionalGroupIdentifierByte`.

`uds2020::DataIdentifierWord` (and the other editions) maps every 16-bit data identifier to either a standard `DataIdentifier`
or an ISO 14229-1 range, such as `Periodic(...)` or `VehicleManufacturerSpecific(...)`.

### ISO 14229-1 editions

`UdsServiceRequest`, `UdsServiceResponse`, `DtcSubFunction`, `DataIdentifier`, `ResponseOnEventType` and `NegativeResponseCode` (and the `...Byte` and `...Word` types) differ between ISO 14229-1 editions,
so each edition has its own types in the `uds2006`, `uds2013` and `uds2020` modules.
Editions that define the same values share the type, e.g. `uds2013::NegativeResponseCode` is the same as `uds2006::NegativeResponseCode`.
All other types do not differ between the editions that define them, and live directly in `uds`.
If the edition is not known in advance, `uds::Edition::from_uds_version` identifies it from the value of
DID `0xFF00` (`uds2013::DataIdentifier::UdsVersion`).

```rust
use automotive_diag::uds::Edition;
use automotive_diag::{uds2013, uds2020};

assert!(uds2013::UdsServiceRequest::from_repr(0x83).is_some()); // AccessTimingParameter
assert!(uds2020::UdsServiceRequest::from_repr(0x83).is_none()); // removed in 2020
assert_eq!(Edition::from_uds_version([3, 0, 0, 0]), Some(Edition::Iso2020));
```

### Matching on `#[non_exhaustive]` enums

Most enums are `#[non_exhaustive]`, so future ISO revisions can add values without a breaking change.
Always include a wildcard `_` arm when matching on them, directly or inside `Standard(..)`.
The per-edition enums are the exception: a published edition does not change, so they are exhaustive.

## Development

* This project is easier to develop with [just](https://github.com/casey/just#readme), a modern alternative to `make`.
  Install it with `cargo install just`.
* To get a list of available commands, run `just`.
* To run tests, use `just test`.

## Credits

The code was forked from the amazing [rnd-ash/ecu_diagnostics](https://github.com/rnd-ash/ecu_diagnostics) project. The
code was forked from the last MIT-versioned code before the MIT to GPL license migration. Initially, this code was
developed as a deprecated [auto_uds](https://crates.io/crates/auto_uds) crate. The `DoIP` definitions were adapted from
the MIT-licensed [samp-reston/doip-definitions](https://github.com/samp-reston/doip-definitions) project.

## License

Licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)
  at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the
Apache-2.0 license, shall be dual-licensed as above, without any
additional terms or conditions.
