use crate::utils::{bin_proto_wrapper_test, enum_impls, python_test, range_enum};

enum_impls!(uds, UdsSessionType, u8);
bin_proto_wrapper_test!(uds, UdsSessionType, UdsSessionTypeByte);

range_enum! {
    /// Any diagnostic session type byte: either a [`UdsSessionType`], or a value of one of its reserved or specific ranges.
    pub enum UdsSessionTypeByte(u8) {
        /// A value defined by [`UdsSessionType`]
        Standard(UdsSessionType),
        /// Reserved by ISO/SAE: all values that are neither defined nor in another range.
        ///
        /// Also holds `0x80..=0xFF`, which are not valid sub-function values (bit 7 is the
        /// suppressPosRspMsgIndicationBit; use `SubFunctionByte::value()` first).
        else IsoSaeReserved(IsoSaeReservedSession),
        /// Vehicle manufacturer specific: `0x40..=0x5F`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificSession) = 0x40..=0x5F,
        /// System supplier specific: `0x60..=0x7E`
        SystemSupplierSpecific(SystemSupplierSpecificSession) = 0x60..=0x7E,
    }
}
python_test!(uds, UdsSessionType, Default, Programming);

/// UDS Diagnostic session modes. Handled by SID 0x10
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum UdsSessionType {
    /// Default diagnostic session mode (ECU is normally in this mode on startup)
    /// This session type does not require the diagnostic server to sent `TesterPresent` messages
    Default = 0x01,

    /// This diagnostic session mode enables all diagnostic services related to flashing or programming
    /// the ECU
    Programming = 0x02,

    /// This diagnostic session mode enabled all diagnostic services and allows adjusting
    /// ECU values
    Extended = 0x03,

    /// This diagnostic session enables all diagnostic services required to support safety system-related functions
    SafetySystem = 0x04,
}
