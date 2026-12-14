use crate::utils::{enum_wrapper, python_test};

enum_wrapper!(uds, ResponseOnEventType, ResponseOnEventTypeByte, display = @"15864467697923846817");
python_test!(
    uds,
    ResponseOnEventType,
    StopResponseOnEvent,
    OnDtcStatusChange
);

/// [`UdsCommand::ResponseOnEvent`](crate::uds::UdsCommand::ResponseOnEvent) `eventType` values.
///
/// Defined in ISO 14229-1:2020 10.9.2.2, Table 140. The `eventType` occupies bits 5..0 of the
/// sub-function byte. Bit 7 is the `suppressPosRspMsgIndicationBit` and bit 6 is `storageState`,
/// so callers must mask the sub-function byte with [`ResponseOnEventType::EVENT_TYPE_MASK`]
/// before converting it to this enum.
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
pub enum ResponseOnEventType {
    /// Stop the response on event
    StopResponseOnEvent = 0x00,
    /// Trigger on DTC status change
    OnDtcStatusChange = 0x01,
    /// Trigger on change of data identifier
    OnChangeOfDataIdentifier = 0x03,
    /// Report the activated events
    ReportActivatedEvents = 0x04,
    /// Start the response on event
    StartResponseOnEvent = 0x05,
    /// Clear the response on event
    ClearResponseOnEvent = 0x06,
    /// Trigger on comparison of values
    OnComparisonOfValues = 0x07,
    /// Report the most recent DTC on status change
    ReportMostRecentDtcOnStatusChange = 0x08,
    /// Report DTC record information on DTC status change
    ReportDtcRecordInformationOnDtcStatusChange = 0x09,
}

impl ResponseOnEventType {
    /// Bit 6 of the eventType sub-function byte: `storageState` (0 = doNotStoreEvent, 1 = storeEvent).
    pub const STORAGE_STATE_BIT: u8 = 0x40;
    /// Mask for the eventType value (bits 5..0) of the sub-function byte.
    pub const EVENT_TYPE_MASK: u8 = 0x3F;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_values() {
        use ResponseOnEventType as T;
        assert_eq!(T::StopResponseOnEvent as u8, 0x00);
        assert_eq!(T::OnDtcStatusChange as u8, 0x01);
        assert_eq!(T::OnChangeOfDataIdentifier as u8, 0x03);
        assert_eq!(T::ReportActivatedEvents as u8, 0x04);
        assert_eq!(T::StartResponseOnEvent as u8, 0x05);
        assert_eq!(T::ClearResponseOnEvent as u8, 0x06);
        assert_eq!(T::OnComparisonOfValues as u8, 0x07);
        assert_eq!(T::ReportMostRecentDtcOnStatusChange as u8, 0x08);
        assert_eq!(T::ReportDtcRecordInformationOnDtcStatusChange as u8, 0x09);
        assert!(T::try_from(0x02u8).is_err());
        assert!(T::try_from(0x0Au8).is_err());
        assert_eq!(
            T::try_from(0x45 & T::EVENT_TYPE_MASK),
            Ok(T::StartResponseOnEvent)
        );
        assert_eq!(T::STORAGE_STATE_BIT, 0x40);
    }

    #[test]
    fn test_masks() {
        use ResponseOnEventType as T;
        // eventType (bits 5..0) and storageState (bit 6) do not overlap and, together with
        // the suppressPosRspMsgIndicationBit (bit 7), cover the whole sub-function byte.
        assert_eq!(T::EVENT_TYPE_MASK & T::STORAGE_STATE_BIT, 0);
        assert_eq!(
            T::EVENT_TYPE_MASK
                | T::STORAGE_STATE_BIT
                | crate::uds::SUPPRESS_POS_RSP_MSG_INDICATION_BIT,
            0xFF
        );
    }
}
