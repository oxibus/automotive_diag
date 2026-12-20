//! UDS routine identifiers (RIDs), used by `RoutineControl` (SID 0x31).

enum_impls!(@tests uds, RoutineIdentifier, u16);
assert_display_hash!(RoutineIdentifier, @"3797302155158666457");
bin_proto_word_wrapper_test!(uds, RoutineIdentifier, RoutineIdentifierWord);
python_test!(
    uds,
    RoutineIdentifier,
    EraseMemory,
    CheckProgrammingDependencies
);

compact_enum! {
    /// Individually standardized UDS routine identifiers (RIDs), used by `RoutineControl` (SID 0x31).
    ///
    /// Use [`RoutineIdentifierWord`] to represent any 16-bit identifier, including the ones that
    /// belong to one of the ranges defined by the standard.
    pub struct RoutineIdentifier(u16) {
        /// Convert a program module to executable form
        ExecuteSpl = 0xE200,

        /// Initiate the deployment of the previously selected ignition loop
        DeployLoopRoutineId = 0xE201,

        /// Erase memory
        EraseMemory = 0xFF00,

        /// Check programming dependencies
        CheckProgrammingDependencies = 0xFF01,
    }
}

range_enum! {
    /// Any 16-bit routine identifier: either a [`RoutineIdentifier`] defined by ISO 14229-1, or a
    /// value of one of its reserved or specific ranges (ISO 14229-1:2020 Annex F).
    pub enum RoutineIdentifierWord(u16) {
        /// A value defined by [`RoutineIdentifier`]
        Standard(RoutineIdentifier),
        /// Tachograph test identifiers: `0x0100..=0x01FF`
        TachographTest(TachographTestRid) = 0x0100..=0x01FF,
        /// Vehicle manufacturer specific: `0x0200..=0xDFFF`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificRid) = 0x0200..=0xDFFF,
        /// OBD test identifiers: `0xE000..=0xE1FF`
        ObdTest(ObdTestRid) = 0xE000..=0xE1FF,
        /// Safety system routine identifiers: `0xE202..=0xE2FF`
        SafetySystem(SafetySystemRid) = 0xE202..=0xE2FF,
        /// System supplier specific: `0xF000..=0xFEFF`
        SystemSupplierSpecific(SystemSupplierSpecificRid) = 0xF000..=0xFEFF,
        /// Reserved by ISO/SAE: `0x0000..=0x00FF`, `0xE300..=0xEFFF`, and `0xFF02..=0xFFFF`.
        else IsoSaeReserved(IsoSaeReservedRid),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spot_values() {
        use RoutineIdentifierWord as W;
        assert_eq!(W::from(0xFF00), W::Standard(RoutineIdentifier::EraseMemory));
        assert_eq!(W::from(0xE200), W::Standard(RoutineIdentifier::ExecuteSpl));
        assert!(matches!(W::from(0x0000), W::IsoSaeReserved(_)));
        assert!(matches!(W::from(0x0100), W::TachographTest(_)));
        assert!(matches!(W::from(0x1234), W::VehicleManufacturerSpecific(_)));
        assert!(matches!(W::from(0xE000), W::ObdTest(_)));
        assert!(matches!(W::from(0xE202), W::SafetySystem(_)));
        assert!(matches!(W::from(0xE300), W::IsoSaeReserved(_)));
        assert!(matches!(W::from(0xF000), W::SystemSupplierSpecific(_)));
        assert!(matches!(W::from(0xFF02), W::IsoSaeReserved(_)));
    }
}
