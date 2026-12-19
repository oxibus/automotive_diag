//! UDS routine identifiers (RIDs), used by `RoutineControl` (SID 0x31).

enum_impls!(@tests uds, RoutineIdentifier, u16);
assert_display_hash!(RoutineIdentifier, @"17644875426724937972");
python_test!(
    uds,
    RoutineIdentifier,
    EraseMemory,
    CheckProgrammingDependencies
);

compact_enum! {
    /// Standardized UDS routine identifiers (RIDs), used by `RoutineControl` (SID 0x31).
    ///
    /// Only the flash programming identifiers are listed; use a plain `u16` for others.
    pub struct RoutineIdentifier(u16) {
        /// Erase memory
        EraseMemory = 0xFF00,

        /// Check programming dependencies
        CheckProgrammingDependencies = 0xFF01,
    }
}
