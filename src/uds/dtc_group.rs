use crate::utils::{enum_wrapper, python_test};

enum_wrapper!(uds, FunctionalGroupIdentifier, FunctionalGroupIdentifierByte, display = @"11244748499597618912");
python_test!(uds, FunctionalGroupIdentifier, Emissions, Safety);

/// `groupOfDTC` value selecting all DTCs (all groups) in a
/// [`UdsCommand::ClearDiagnosticInformation`](crate::uds::UdsCommand::ClearDiagnosticInformation) request.
///
/// Defined in ISO 14229-1:2020 Annex D.1, Table D.1.
pub const DTC_GROUP_ALL: u32 = 0xFF_FFFF;

/// Start of the `groupOfDTC` range reserved by ISO/SAE (`0x00_0000..=0x00_00FF`).
pub const DTC_GROUP_ISO_SAE_RESERVED_START: u32 = 0x00_0000;
/// End (inclusive) of the `groupOfDTC` range reserved by ISO/SAE.
pub const DTC_GROUP_ISO_SAE_RESERVED_END: u32 = 0x00_00FF;

/// Start of the vehicle manufacturer specific `groupOfDTC` range (`0x00_0100..=0xFF_FEFF`).
pub const DTC_GROUP_VEHICLE_MANUFACTURER_START: u32 = 0x00_0100;
/// End (inclusive) of the vehicle manufacturer specific `groupOfDTC` range.
pub const DTC_GROUP_VEHICLE_MANUFACTURER_END: u32 = 0xFF_FEFF;

/// Prefix of the functional-group `groupOfDTC` values: the upper two bytes are `0xFFFF`
/// and the lowest byte is a [`FunctionalGroupIdentifier`] (`0xFF_FF00..=0xFF_FFFE`).
pub const DTC_GROUP_FUNCTIONAL_PREFIX: u32 = 0xFF_FF00;

/// `groupOfDTC` value selecting the emissions-system-related DTCs
/// ([`FunctionalGroupIdentifier::Emissions`]).
pub const DTC_GROUP_EMISSIONS_SYSTEM: u32 = DTC_GROUP_FUNCTIONAL_PREFIX
    | u32::from_be_bytes([0, 0, 0, FunctionalGroupIdentifier::Emissions.to_repr()]);

/// `groupOfDTC` value selecting the safety-system-related DTCs
/// ([`FunctionalGroupIdentifier::Safety`]).
pub const DTC_GROUP_SAFETY_SYSTEM: u32 = DTC_GROUP_FUNCTIONAL_PREFIX
    | u32::from_be_bytes([0, 0, 0, FunctionalGroupIdentifier::Safety.to_repr()]);

/// `groupOfDTC` value selecting the VOBD-system-related DTCs
/// ([`FunctionalGroupIdentifier::Vobd`]).
pub const DTC_GROUP_VOBD_SYSTEM: u32 = DTC_GROUP_FUNCTIONAL_PREFIX
    | u32::from_be_bytes([0, 0, 0, FunctionalGroupIdentifier::Vobd.to_repr()]);

/// Functional group identifier: the lowest byte of a 3-byte `groupOfDTC` whose upper two bytes
/// are `0xFFFF`, as used by
/// [`UdsCommand::ClearDiagnosticInformation`](crate::uds::UdsCommand::ClearDiagnosticInformation).
/// Combine with [`DTC_GROUP_FUNCTIONAL_PREFIX`], e.g. [`DTC_GROUP_EMISSIONS_SYSTEM`] is `0xFF_FF33`.
///
/// Defined in ISO 14229-1:2020 Annex D.1, Table D.1.
///
/// Values not listed here are covered by
/// [`FunctionalGroupIdentifierByte::Extended`](crate::ByteWrapper::Extended):
/// `0x00..=0x32`, `0x34..=0xCF`, `0xE0..=0xFD` and `0xFF` are reserved by ISO/SAE
/// (`0xFF` is instead used with the `0xFFFF` prefix as the "all groups" value, see [`DTC_GROUP_ALL`]),
/// and `0xD1..=0xDF` are legislative-system specific.
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "display", derive(displaydoc::Display))]
#[cfg_attr(feature = "display", ignore_extra_doc_attributes)]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum FunctionalGroupIdentifier {
    /// Emissions-system group of DTCs
    Emissions = 0x33,
    /// Safety-system group of DTCs
    Safety = 0xD0,
    /// VOBD-system group of DTCs
    Vobd = 0xFE,
}
