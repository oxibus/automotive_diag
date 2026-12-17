range_enum! {
    /// Classification of a 16-bit `DoIP` logical address, as per ISO 13400-2:2019, Table 2
    /// ("Logical address ranges"). Every `u16` maps to exactly one variant, and converts back to
    /// the same value.
    pub enum LogicalAddress(u16) {
        /// Vehicle manufacturer specific: `0x0001..=0x0DFF` and `0x1000..=0x7FFF`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificAddress) = 0x0001..=0x0DFF | 0x1000..=0x7FFF,
        /// External legislated diagnostic test equipment (OBD/WWH-OBD tester): `0x0E00..=0x0E7F`
        ExternalLegislatedTestEquipment(ExternalLegislatedTestEquipmentAddress) = 0x0E00..=0x0E7F,
        /// External vehicle manufacturer specific diagnostic test equipment: `0x0E80..=0x0EFF`
        ExternalVehicleManufacturerTestEquipment(ExternalVehicleManufacturerTestEquipmentAddress) = 0x0E80..=0x0EFF,
        /// Internal (on-board) data collection / diagnostic equipment: `0x0F00..=0x0F7F`
        InternalDataCollection(InternalDataCollectionAddress) = 0x0F00..=0x0F7F,
        /// External (off-board) data collection equipment: `0x0F80..=0x0FFF`
        ExternalDataCollection(ExternalDataCollectionAddress) = 0x0F80..=0x0FFF,
        /// Reserved for the SAE Truck & Bus Control and Communication Committee: `0xD000..=0xDFFF`
        SaeTruckAndBusReserved(SaeTruckAndBusReservedAddress) = 0xD000..=0xDFFF,
        /// Functional group address reserved by ISO/SAE, e.g. for WWH-OBD: `0xE000..=0xE3FF`
        IsoSaeFunctional(IsoSaeFunctionalAddress) = 0xE000..=0xE3FF,
        /// Vehicle manufacturer specific functional group address: `0xE400..=0xEFFF`
        VehicleManufacturerFunctional(VehicleManufacturerFunctionalAddress) = 0xE400..=0xEFFF,
        /// Reserved by ISO/SAE: `0x0000`, `0x8000..=0xCFFF` and `0xF000..=0xFFFF`
        else IsoSaeReserved(IsoSaeReservedAddress),
    }
}

impl LogicalAddress {
    /// Returns true for functional group addresses (`0xE000..=0xEFFF`), which address a group
    /// of nodes rather than a single one.
    #[must_use]
    pub const fn is_functional(self) -> bool {
        matches!(
            self,
            Self::IsoSaeFunctional(_) | Self::VehicleManufacturerFunctional(_)
        )
    }
}

#[cfg(test)]
mod tests {
    use LogicalAddress as L;

    use super::*;

    #[test]
    fn boundaries() {
        let cases: &[(u16, &str)] = &[
            (0x0000, "IsoSaeReserved"),
            (0x0001, "VehicleManufacturerSpecific"),
            (0x0DFF, "VehicleManufacturerSpecific"),
            (0x0E00, "ExternalLegislatedTestEquipment"),
            (0x0E7F, "ExternalLegislatedTestEquipment"),
            (0x0E80, "ExternalVehicleManufacturerTestEquipment"),
            (0x0EFF, "ExternalVehicleManufacturerTestEquipment"),
            (0x0F00, "InternalDataCollection"),
            (0x0F7F, "InternalDataCollection"),
            (0x0F80, "ExternalDataCollection"),
            (0x0FFF, "ExternalDataCollection"),
            (0x1000, "VehicleManufacturerSpecific"),
            (0x7FFF, "VehicleManufacturerSpecific"),
            (0x8000, "IsoSaeReserved"),
            (0xCFFF, "IsoSaeReserved"),
            (0xD000, "SaeTruckAndBusReserved"),
            (0xDFFF, "SaeTruckAndBusReserved"),
            (0xE000, "IsoSaeFunctional"),
            (0xE3FF, "IsoSaeFunctional"),
            (0xE400, "VehicleManufacturerFunctional"),
            (0xEFFF, "VehicleManufacturerFunctional"),
            (0xF000, "IsoSaeReserved"),
            (0xFFFF, "IsoSaeReserved"),
        ];
        for &(value, name) in cases {
            let addr = L::from_raw(value);
            assert_eq!(value, addr.get());
            assert_eq!(name, addr.variant_name(), "{value:#06X}");
        }
    }

    #[test]
    fn functional() {
        for value in u16::MIN..=u16::MAX {
            assert_eq!(
                L::from_raw(value).is_functional(),
                (0xE000..=0xEFFF).contains(&value)
            );
        }
        assert!(!L::from_raw(0xDFFF).is_functional());
        assert!(L::from_raw(0xE000).is_functional());
        assert!(L::from_raw(0xEFFF).is_functional());
        assert!(!L::from_raw(0xF000).is_functional());
        assert!(!L::from_raw(0x0E00).is_functional());
    }
}
