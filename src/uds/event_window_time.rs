enum_wrapper!(uds, EventWindowTime, EventWindowTimeByte);
python_test!(
    uds,
    EventWindowTime,
    InfiniteTimeToResponse,
    ShortEventWindowTime
);

/// [`UdsCommand::ResponseOnEvent`](crate::uds2020::UdsCommand::ResponseOnEvent) `eventWindowTime` values.
///
/// Defined in ISO 14229-1:2020 10.9.2.3 (`eventWindowTime` parameter definition). All other
/// values (`0x00`, `0x01`, and `0x09..=0xFF`) are reserved by ISO/SAE, and are held by
/// [`EventWindowTimeByte::Extended`].
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum EventWindowTime {
    /// The event window stays open until it is stopped explicitly: `infiniteTimeToResponse`
    InfiniteTimeToResponse = 0x02,
    /// Short event window (duration is vehicle manufacturer specific): `shortEventWindowTime`
    ShortEventWindowTime = 0x03,
    /// Medium event window (duration is vehicle manufacturer specific): `mediumEventWindowTime`
    MediumEventWindowTime = 0x04,
    /// Long event window (duration is vehicle manufacturer specific): `longEventWindowTime`
    LongEventWindowTime = 0x05,
    /// The event window lasts until the end of the power cycle: `powerWindowTime`
    PowerWindowTime = 0x06,
    /// The event window lasts until the end of the ignition cycle: `ignitionWindowTime`
    IgnitionWindowTime = 0x07,
    /// The event window is controlled by a vehicle manufacturer specific trigger:
    /// `manufacturerTriggerEventWindowTime`
    ManufacturerTriggerEventWindowTime = 0x08,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_window_time_values() {
        for v in 0..=0xFF_u8 {
            let b = EventWindowTimeByte::from(v);
            assert_eq!(
                matches!(b, EventWindowTimeByte::Standard(_)),
                (0x02..=0x08).contains(&v)
            );
        }
        assert_eq!(EventWindowTime::InfiniteTimeToResponse as u8, 0x02);
        assert_eq!(
            EventWindowTime::ManufacturerTriggerEventWindowTime as u8,
            0x08
        );
    }
}
