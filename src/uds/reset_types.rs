use crate::utils::{bin_proto_wrapper_test, enum_impls, python_test, range_enum};

enum_impls!(uds, ResetType, u8);
bin_proto_wrapper_test!(uds, ResetType, ResetTypeByte);

range_enum! {
    /// Any reset type byte: either a [`ResetType`], or a value of one of its reserved or specific ranges.
    pub enum ResetTypeByte(u8) {
        /// A value defined by [`ResetType`]
        Standard(ResetType),
        /// Reserved by ISO/SAE: all values that are neither defined nor in another range.
        ///
        /// Also holds `0x80..=0xFF`, which are not valid sub-function values (bit 7 is the
        /// suppressPosRspMsgIndicationBit; use `SubFunctionByte::value()` first).
        else IsoSaeReserved(IsoSaeReservedReset),
        /// Vehicle manufacturer specific: `0x40..=0x5F`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificReset) = 0x40..=0x5F,
        /// System supplier specific: `0x60..=0x7E`
        SystemSupplierSpecific(SystemSupplierSpecificReset) = 0x60..=0x7E,
    }
}
python_test!(uds, ResetType, HardReset, SoftReset);

/// Reset ECU subcommand
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ResetType {
    /// Signals the ECU to perform a hard-reset,
    /// simulating a forceful power off/on cycle
    ///
    /// This might result in both non-volatile memory and volatile memory locations being re-initialized
    HardReset = 0x01,

    /// Signals the ECU to perform a simulated key off/on cycle,
    /// simulating the usual key-off/on cycle
    ///
    /// This typically results in the preservation of non-volatile memory,
    /// but volatile memory will be re-initialized
    KeyOffReset = 0x02,

    /// Signals the ECU to perform a soft reset, simply rebooting the current
    /// application running on it.
    ///
    /// This will result in the preservation of both non-volatile and volatile memory
    SoftReset = 0x03,

    /// Enables a rapid power shutdown on the ECU during a key-off cycle.
    ///
    /// IMPORTANT: Once this has been used, the diagnostic server **cannot** send
    /// any other messages other than `ECUReset` in order to not disturb the rapid power
    /// shutdown function.
    EnableRapidPowerShutDown = 0x04,

    /// Disables a rapid power shutdown on the ECU during a key-off cycle.
    DisableRapidPowerShutDown = 0x05,
}
