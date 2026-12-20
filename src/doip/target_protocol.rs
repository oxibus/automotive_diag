enum_impls!(doip, TargetProtocol, u8);
assert_display_hash!(TargetProtocol, @"16220325056389040522");
bin_proto_wrapper_test!(doip, TargetProtocol, TargetProtocolByte);
python_test!(doip, TargetProtocol, CanClassic, CanFd);

range_enum! {
    /// Any target protocol byte: either a [`TargetProtocol`], or a value of its reserved or
    /// manufacturer specific ranges.
    pub enum TargetProtocolByte(u8) {
        /// A value defined by [`TargetProtocol`]
        Standard(TargetProtocol),
        /// Vehicle manufacturer specific: `0xE0..=0xFE`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificTargetProtocol) = 0xE0..=0xFE,
        /// Reserved by ISO/SAE: `0x00`, `0x08..=0xDF` and `0xFF`
        else IsoSaeReserved(IsoSaeReservedTargetProtocol),
    }
}

/// The vehicle sub-network protocol that a transport protocol status message refers to.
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
pub enum TargetProtocol {
    /// Classical CAN
    CanClassic = 0x01,

    /// CAN FD
    CanFd = 0x02,

    /// LIN
    Lin = 0x03,

    /// `FlexRay`
    FlexRay = 0x04,

    /// K-Line
    KLine = 0x05,

    /// CXPI
    Cxpi = 0x06,

    /// Ethernet
    Ethernet = 0x07,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries() {
        let cases: &[(u8, &str)] = &[
            (0x00, "IsoSaeReserved"),
            (0x01, "Standard"),
            (0x07, "Standard"),
            (0x08, "IsoSaeReserved"),
            (0xDF, "IsoSaeReserved"),
            (0xE0, "VehicleManufacturerSpecific"),
            (0xFE, "VehicleManufacturerSpecific"),
            (0xFF, "IsoSaeReserved"),
        ];
        for &(value, name) in cases {
            let protocol = TargetProtocolByte::from_raw(value);
            assert_eq!(value, protocol.get());
            assert_eq!(name, protocol.variant_name(), "{value:#04X}");
        }
    }
}
