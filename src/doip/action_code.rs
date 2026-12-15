use crate::utils::{
    assert_display_hash, bin_proto_wrapper_test, enum_impls, python_test, range_enum,
};

enum_impls!(doip, ActionCode, u8);
assert_display_hash!(ActionCode, @"11975332154751864497");
bin_proto_wrapper_test!(doip, ActionCode, ActionCodeByte);

range_enum! {
    /// Any further action code byte: either an [`ActionCode`], or a value of one of its reserved or OEM specific ranges.
    pub enum ActionCodeByte(u8) {
        /// A value defined by [`ActionCode`]
        Standard(ActionCode),
        /// Reserved by ISO/SAE: all values that are neither defined nor in another range
        else IsoSaeReserved(IsoSaeReservedActionCode),
        /// OEM specific: `0x11..=0xFF`
        OemSpecific(OemSpecificActionCode) = 0x11..=0xFF,
    }
}
python_test!(
    doip,
    ActionCode,
    NoFurtherActionRequired,
    RoutingActivationRequired
);

/// Used in Vehicle Announcement Messages to give next steps.
///
/// Used to inform the client of further actions which need to be taken on a
/// `DoIP` server.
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
pub enum ActionCode {
    /// No Further Action Required
    NoFurtherActionRequired = 0x00,

    /// Routing Activation Required
    RoutingActivationRequired = 0x10,
}
