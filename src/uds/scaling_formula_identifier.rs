use crate::utils::{
    assert_display_hash, bin_proto_wrapper_test, enum_impls, python_test, range_enum,
};

enum_impls!(uds, FormulaIdentifier, u8);
assert_display_hash!(FormulaIdentifier, @"13686963234527574736");
bin_proto_wrapper_test!(uds, FormulaIdentifier, FormulaIdentifierByte);

range_enum! {
    /// Any `formulaIdentifier` byte: either a [`FormulaIdentifier`] defined by ISO 14229-1:2020
    /// Annex C.3, Table C.2, or a value of one of its reserved or manufacturer specific ranges.
    pub enum FormulaIdentifierByte(u8) {
        /// A formula defined by ISO 14229-1
        Standard(FormulaIdentifier),
        /// Reserved by ISO/SAE: `0x0A..=0x7F`
        else IsoSaeReserved(IsoSaeReservedFormula),
        /// Vehicle manufacturer specific: `0x80..=0xFF`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificFormula) = 0x80..=0xFF,
    }
}
python_test!(uds, FormulaIdentifier, LinearFormula, Offset);

/// `formulaIdentifier` values, used by [`ScalingType::Formula`](crate::uds::ScalingType::Formula)
/// scaling data in [`UdsCommand::ReadScalingDataByIdentifier`](crate::uds::UdsCommand::ReadScalingDataByIdentifier)
/// responses. The formula converts a raw value `x` into the presented value `y` using the
/// constants `C0`, `C1`, `C2` that follow the identifier.
///
/// Defined in ISO 14229-1:2020 Annex C.3, Table C.2.
///
/// Use [`FormulaIdentifierByte`] to represent any byte, including the ISO/SAE reserved
/// (`0x0A..=0x7F`) and vehicle manufacturer specific (`0x80..=0xFF`) values.
///
/// The unit/format identifiers from Annex C.3 (Table C.3) are modeled by
/// [`ScalingExtension`](crate::uds::ScalingExtension).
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
pub enum FormulaIdentifier {
    /// Linear formula: `y = C0 * x + C1`
    LinearFormula = 0x00,
    /// Linear scale with offset: `y = C0 * (x + C1)`
    LinearScaleWithOffset = 0x01,
    /// Reciprocal with scale and offset: `y = C0 / (x + C1) + C2`
    ReciprocalWithScaleAndOffset = 0x02,
    /// Scaled reciprocal: `y = x / C0 + C1`
    ScaledReciprocal = 0x03,
    /// Offset then scale: `y = (x + C0) / C1`
    OffsetThenScale = 0x04,
    /// Rational formula: `y = (x + C0) / C1 + C2`
    RationalFormula = 0x05,
    /// Linear scale: `y = C0 * x`
    LinearScale = 0x06,
    /// Reciprocal: `y = x / C0`
    Reciprocal = 0x07,
    /// Offset: `y = x + C0`
    Offset = 0x08,
    /// Ratio scale: `y = x * C0 / C1`
    RatioScale = 0x09,
}
