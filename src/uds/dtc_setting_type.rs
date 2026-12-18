enum_impls!(uds, DtcSettingType, u8);
bin_proto_wrapper_test!(uds, DtcSettingType, DtcSettingTypeByte);

range_enum! {
    /// Any `DTCSettingType` byte: either a [`DtcSettingType`], or a value of one of its reserved
    /// or specific ranges (ISO 14229-1:2020 9.7.2, `DTCSettingType` parameter definition).
    pub enum DtcSettingTypeByte(u8) {
        /// A value defined by [`DtcSettingType`]
        Standard(DtcSettingType),
        /// Vehicle manufacturer specific: `0x40..=0x5F`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificDtcSetting) = 0x40..=0x5F,
        /// System supplier specific: `0x60..=0x7E`
        SystemSupplierSpecific(SystemSupplierSpecificDtcSetting) = 0x60..=0x7E,
        /// Reserved by ISO/SAE: `0x00`, `0x03..=0x3F`, and `0x7F`.
        ///
        /// Also holds `0x80..=0xFF`, which are not valid sub-function values (bit 7 is the
        /// suppressPosRspMsgIndicationBit; use `SubFunctionByte::value()` first).
        else IsoSaeReserved(IsoSaeReservedDtcSetting),
    }
}
python_test!(uds, DtcSettingType, On, Off);

/// [`UdsServiceRequest::ControlDtcSetting`](crate::uds2020::UdsServiceRequest::ControlDtcSetting) sub-function definitions
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum DtcSettingType {
    /// Resumes the updating of DTC status bits according to normal operating conditions
    On = 0x01,

    /// Stops the updating of DTC status bits in the server
    Off = 0x02,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        use DtcSettingTypeByte as B;
        assert!(matches!(B::from(0x00), B::IsoSaeReserved(_)));
        assert!(matches!(B::from(0x01), B::Standard(_)));
        assert!(matches!(B::from(0x40), B::VehicleManufacturerSpecific(_)));
        assert!(matches!(B::from(0x5F), B::VehicleManufacturerSpecific(_)));
        assert!(matches!(B::from(0x60), B::SystemSupplierSpecific(_)));
        assert!(matches!(B::from(0x7E), B::SystemSupplierSpecific(_)));
        assert!(matches!(B::from(0x7F), B::IsoSaeReserved(_)));
        assert!(matches!(B::from(0x3F), B::IsoSaeReserved(_)));
    }
}
