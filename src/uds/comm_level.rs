enum_wrapper!(uds, CommunicationLevel, CommunicationLevelByte);
python_test!(uds, CommunicationLevel, EnableRxAndTx, EnableRxDisableTx);

/// Communication level toggle
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum CommunicationLevel {
    /// Both receiving and sending are on for the given communicationType.
    EnableRxAndTx = 0x00,
    /// Receiving is on, sending is off for the given communicationType.
    EnableRxDisableTx = 0x01,
    /// Receiving is off, sending is on for the given communicationType.
    DisableRxEnableTx = 0x02,
    /// Both receiving and sending are off for the given communicationType.
    DisableRxAndTx = 0x03,
    /// The addressed bus master moves its sub-bus segment to diagnostic-only scheduling.
    EnableRxAndDisableTxWithEnhancedAddressInformation = 0x04,
    /// The addressed bus master moves its sub-bus segment to application scheduling.
    EnableRxAndTxWithEnhancedAddressInformation = 0x05,
}
