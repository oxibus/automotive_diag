enum_impls!(uds, LinkControlType, u8);
bin_proto_wrapper_test!(uds, LinkControlType, LinkControlTypeByte);

range_enum! {
    /// Any `linkControlType` byte: either a [`LinkControlType`], or a value of one of its reserved
    /// or specific ranges (ISO 14229-1:2020 9.6.2, `linkControlType` parameter definition).
    pub enum LinkControlTypeByte(u8) {
        /// A value defined by [`LinkControlType`]
        Standard(LinkControlType),
        /// Vehicle manufacturer specific: `0x40..=0x5F`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificLinkControl) = 0x40..=0x5F,
        /// System supplier specific: `0x60..=0x7E`
        SystemSupplierSpecific(SystemSupplierSpecificLinkControl) = 0x60..=0x7E,
        /// Reserved by ISO/SAE: `0x00`, `0x04..=0x3F`, and `0x7F`.
        ///
        /// Also holds `0x80..=0xFF`, which are not valid sub-function values (bit 7 is the
        /// suppressPosRspMsgIndicationBit; use `SubFunctionByte::value()` first).
        else IsoSaeReserved(IsoSaeReservedLinkControl),
    }
}
python_test!(
    uds,
    LinkControlType,
    VerifyModeTransitionWithFixedParameter,
    TransitionMode
);

/// [`UdsServiceRequest::LinkControl`](crate::uds2020::UdsServiceRequest::LinkControl) sub-function definitions
///
/// The fixed baud-rate parameters used with [`Self::VerifyModeTransitionWithFixedParameter`]
/// are defined by [`LinkControlModeIdentifier`](crate::uds::LinkControlModeIdentifier).
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum LinkControlType {
    /// Verifies whether a mode transition with a predefined parameter,
    /// specified by the `linkControlModeIdentifier` data-parameter, can be performed
    VerifyModeTransitionWithFixedParameter = 0x01,

    /// Verifies whether a mode transition with a specific parameter,
    /// specified by the `linkRecord` data-parameter, can be performed
    VerifyModeTransitionWithSpecificParameter = 0x02,

    /// Requests the server to transition the data link into the mode verified in the preceding request
    TransitionMode = 0x03,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        use LinkControlTypeByte as B;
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
