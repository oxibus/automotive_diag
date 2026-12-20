enum_impls!(doip, TpStatusCode, u8);
assert_display_hash!(TpStatusCode, @"10870932903831738088");
bin_proto_wrapper_test!(doip, TpStatusCode, TpStatusCodeByte);
python_test!(doip, TpStatusCode, Success, GeneralError);

range_enum! {
    /// Any transport protocol status code byte: either a [`TpStatusCode`], or a result code mapped
    /// from the sub-network transport protocol.
    pub enum TpStatusCodeByte(u8) {
        /// A value defined by [`TpStatusCode`]
        Standard(TpStatusCode),
        /// Result code mapped from the sub-network transport protocol: `0x01..=0xFE`
        else SubNetworkResult(SubNetworkTpStatusCode),
    }
}

/// The transport protocol status codes defined by ISO 13400-2. All other values are result codes
/// of the sub-network transport protocol, see [`TpStatusCodeByte`].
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
pub enum TpStatusCode {
    /// Success (`T_OK`)
    ///
    /// Not used with [`TpStatusType::Rx`](super::TpStatusType::Rx).
    Success = 0x00,

    /// General error (`T_ERROR`)
    ///
    /// Not used with [`TpStatusType::StartOfMessage`](super::TpStatusType::StartOfMessage).
    GeneralError = 0xFF,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries() {
        let cases: &[(u8, &str)] = &[
            (0x00, "Standard"),
            (0x01, "SubNetworkResult"),
            (0xFE, "SubNetworkResult"),
            (0xFF, "Standard"),
        ];
        for &(value, name) in cases {
            let code = TpStatusCodeByte::from_raw(value);
            assert_eq!(value, code.get());
            assert_eq!(name, code.variant_name(), "{value:#04X}");
        }
    }
}
