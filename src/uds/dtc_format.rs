use crate::utils::{enum_wrapper, python_test};

enum_wrapper!(uds, DtcFormatIdentifier, DtcFormatIdentifierByte, display = @"8657526071474063019");
python_test!(uds, DtcFormatIdentifier, SaeJ2012DaFormat00, Iso14229Format);

/// `DTCFormatIdentifier` values reported in
/// [`UdsCommand::ReadDTCInformation`](crate::uds::UdsCommand::ReadDTCInformation) responses.
///
/// Defined in ISO 14229-1:2020 Annex D.4, Table D.14.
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
pub enum DtcFormatIdentifier {
    /// SAE J2012-DA DTC format 00
    ///
    /// ISO identifier: `SAE_J2012-DA_DTCFormat_00`
    SaeJ2012DaFormat00 = 0x00,
    /// ISO 14229-1 DTC format
    ///
    /// ISO identifier: `ISO_14229-1_DTCFormat`
    Iso14229Format = 0x01,
    /// SAE J1939-73 DTC format
    ///
    /// ISO identifier: `SAE_J1939-73_DTCFormat`
    SaeJ1939Format = 0x02,
    /// ISO 11992-4 DTC format
    ///
    /// ISO identifier: `ISO_11992-4_DTCFormat`
    Iso11992Format = 0x03,
    /// SAE J2012-DA DTC format 04
    ///
    /// ISO identifier: `SAE_J2012-DA_DTCFormat_04`
    SaeJ2012DaFormat04 = 0x04,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_values() {
        use DtcFormatIdentifier as T;
        assert_eq!(u8::from(T::SaeJ2012DaFormat00), 0x00);
        assert_eq!(u8::from(T::Iso14229Format), 0x01);
        assert_eq!(u8::from(T::SaeJ1939Format), 0x02);
        assert_eq!(u8::from(T::Iso11992Format), 0x03);
        assert_eq!(u8::from(T::SaeJ2012DaFormat04), 0x04);
        assert_eq!(T::try_from(0x02u8), Ok(T::SaeJ1939Format));
        assert!(T::try_from(0x05u8).is_err());
        assert!(T::try_from(0xFFu8).is_err());
    }
}
