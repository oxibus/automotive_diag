edition_display_hash!(ResponseOnEventType, @"[10142705940674777783, 10142705940674777783, 15864467697923846817]");

edition_enum! {
    /// [`UdsServiceRequest::ResponseOnEvent`] `eventType` values.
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
        ///
        /// Stops the server from sending responses on event; the configured event logic is preserved
        /// and can be restarted with [`StartResponseOnEvent`](Self::StartResponseOnEvent).
        StopResponseOnEvent = 0x00,
        /// Trigger on DTC status change
        ///
        /// Configures the server to send a response whenever a DTC status change matches the provided `DTCStatusMask`.
        OnDtcStatusChange = 0x01,
        /// Trigger on change of data identifier
        ///
        /// Configures the server to send a response when an internal data record identified by a dataIdentifier changes.
        OnChangeOfDataIdentifier = 0x03,
        /// Report the activated events
        ///
        /// Requests the server to report all events currently activated via this service.
        ReportActivatedEvents = 0x04,
        /// Start the response on event
        ///
        /// Activates the previously configured event logic and starts the event window timer.
        StartResponseOnEvent = 0x05,
        /// Clear the response on event
        ///
        /// Clears the configured event logic and stops the server from sending responses on event.
        ClearResponseOnEvent = 0x06,
        /// Trigger on comparison of values
        ///
        /// Configures the server to send a response when a specific measurement value comparison result is positive.
        OnComparisonOfValues = 0x07,
    }
    until2013 {
        /// Trigger on timer interrupt
        ///
        /// Configures the server to send a response when the event timer expires.
        ///
        /// Defined in ISO 14229-1:2006 and ISO 14229-1:2013, removed from the 2020 edition.
        OnTimerInterrupt = 0x02,
    }
    since2013 {}
    since2020 {
        /// Report the most recent DTC on status change
        ///
        /// Requests the server to report the most recent DTC with a testFailed or confirmedDTC bit transition from 0 to 1.
        ///
        /// Added in ISO 14229-1:2020.
        ReportMostRecentDtcOnStatusChange = 0x08,
        /// Report DTC record information on DTC status change
        ///
        /// Requests the server to report DTC record information when a DTC status change matches the provided `DTCStatusMask`.
        ///
        /// Added in ISO 14229-1:2020.
        ReportDtcRecordInformationOnDtcStatusChange = 0x09,
    }
    macros {
        enum_wrapper!(ResponseOnEventType, ResponseOnEventTypeByte);
        python_test!(ResponseOnEventType, StopResponseOnEvent, OnDtcStatusChange);
    }

    impl ResponseOnEventType {
        /// Bit 6 of the eventType sub-function byte: `storageState` (0 = doNotStoreEvent, 1 = storeEvent).
        pub const STORAGE_STATE_BIT: u8 = 0x40;
        /// Mask for the eventType value (bits 5..0) of the sub-function byte.
        pub const EVENT_TYPE_MASK: u8 = 0x3F;
    }

    /// Decoded form of the [`UdsServiceRequest::ResponseOnEvent`]
    /// sub-function byte (ISO 14229-1:2020 10.9.2.2).
    ///
    /// The byte packs three independent fields:
    /// - bits 5..0: the event type (Table 140), kept as a [`ResponseOnEventTypeByte`] so values
    ///   outside the known set survive as `Extended`,
    /// - bit 6: the storage state (Table 139), `true` meaning the event is to be stored,
    /// - bit 7: the suppress-positive-response indication bit (9.2.2, Table 11).
    ///
    /// Decoding with [`From<u8>`] is lossless for all 256 byte values. Encoding back to `u8` only
    /// uses the low 6 bits of the event type: an `Extended(x)` with `x > 0x3F` is truncated, so bits
    /// 6 and 7 of the result always come from the boolean fields.
    #[derive(Debug, Copy, Clone, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct ResponseOnEventSubFunction {
        /// Event type, bits 5..0 (Table 140).
        pub event_type: ResponseOnEventTypeByte,
        /// Storage state, bit 6 (Table 139): `true` means the event is stored.
        pub storage_state: bool,
        /// Suppress-positive-response indication, bit 7 (9.2.2, Table 11).
        pub suppress_pos_rsp_msg: bool,
    }

    impl ResponseOnEventSubFunction {
        /// Creates a sub-function with the given event type, storage state `false` and
        /// positive response not suppressed.
        #[must_use]
        pub const fn new(event_type: ResponseOnEventTypeByte) -> Self {
            Self {
                event_type,
                storage_state: false,
                suppress_pos_rsp_msg: false,
            }
        }

        /// Returns a copy with the `storageState` (bit 6, Table 139) set to `storage_state`.
        #[must_use]
        pub const fn with_storage_state(self, storage_state: bool) -> Self {
            Self {
                storage_state,
                ..self
            }
        }

        /// Returns a copy with the `suppressPosRspMsgIndicationBit` (bit 7, 9.2.2, Table 11) set to
        /// `suppress_pos_rsp_msg`.
        #[must_use]
        pub const fn with_suppress_pos_rsp_msg(self, suppress_pos_rsp_msg: bool) -> Self {
            Self {
                suppress_pos_rsp_msg,
                ..self
            }
        }
    }

    impl From<ResponseOnEventType> for ResponseOnEventSubFunction {
        fn from(value: ResponseOnEventType) -> Self {
            Self::new(ResponseOnEventTypeByte::Standard(value))
        }
    }

    impl From<ResponseOnEventTypeByte> for ResponseOnEventSubFunction {
        fn from(value: ResponseOnEventTypeByte) -> Self {
            Self::new(value)
        }
    }

    impl Default for ResponseOnEventSubFunction {
        /// Stop-response-on-event, event not stored, positive response not suppressed (byte `0x00`).
        fn default() -> Self {
            Self {
                event_type: ResponseOnEventTypeByte::Standard(ResponseOnEventType::StopResponseOnEvent),
                storage_state: false,
                suppress_pos_rsp_msg: false,
            }
        }
    }

    impl From<u8> for ResponseOnEventSubFunction {
        fn from(value: u8) -> Self {
            Self {
                event_type: ResponseOnEventTypeByte::from(value & ResponseOnEventType::EVENT_TYPE_MASK),
                storage_state: value & ResponseOnEventType::STORAGE_STATE_BIT != 0,
                suppress_pos_rsp_msg: value & crate::uds::SUPPRESS_POS_RSP_MSG_INDICATION_BIT != 0,
            }
        }
    }

    impl From<ResponseOnEventSubFunction> for u8 {
        /// Packs the fields into a sub-function byte. The event type is truncated to its low 6 bits.
        fn from(value: ResponseOnEventSubFunction) -> Self {
            let mut byte = u8::from(value.event_type) & ResponseOnEventType::EVENT_TYPE_MASK;
            if value.storage_state {
                byte |= ResponseOnEventType::STORAGE_STATE_BIT;
            }
            if value.suppress_pos_rsp_msg {
                byte |= crate::uds::SUPPRESS_POS_RSP_MSG_INDICATION_BIT;
            }
            byte
        }
    }

    #[cfg(feature = "bin-proto")]
    impl<E, Ctx> bin_proto::BitEncode<E, Ctx> for ResponseOnEventSubFunction
    where
        E: bin_proto::Endianness,
    {
        fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, (): ()) -> bin_proto::Result<()>
        where
            W: bin_proto::BitWrite + ?Sized,
        {
            <u8 as bin_proto::BitEncode<E, _>>::encode(&u8::from(*self), write, ctx, ())
        }
    }

    #[cfg(feature = "bin-proto")]
    impl<E, Ctx> bin_proto::BitDecode<E, Ctx> for ResponseOnEventSubFunction
    where
        E: bin_proto::Endianness,
    {
        fn decode<R>(read: &mut R, ctx: &mut Ctx, (): ()) -> bin_proto::Result<Self>
        where
            R: bin_proto::BitRead + ?Sized,
        {
            <u8 as bin_proto::BitDecode<E, _>>::decode(read, ctx, ()).map(Self::from)
        }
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

        fn sub(
            event_type: ResponseOnEventTypeByte,
            storage: bool,
            suppress: bool,
        ) -> ResponseOnEventSubFunction {
            ResponseOnEventSubFunction {
                event_type,
                storage_state: storage,
                suppress_pos_rsp_msg: suppress,
            }
        }

        #[test]
        fn sub_function_round_trip_all_bytes() {
            for b in 0..=0xFF_u8 {
                let d = ResponseOnEventSubFunction::from(b);
                assert_eq!(u8::from(d), b);
                assert_eq!(d.event_type, ResponseOnEventTypeByte::from(b & 0x3F));
            }
        }

        #[test]
        fn sub_function_bit_isolation() {
            for b in 0..=0xFF_u8 {
                let d = ResponseOnEventSubFunction::from(b);
                let s = ResponseOnEventSubFunction::from(b ^ 0x40);
                assert_eq!(s.event_type, d.event_type);
                assert_eq!(s.storage_state, !d.storage_state);
                assert_eq!(s.suppress_pos_rsp_msg, d.suppress_pos_rsp_msg);
                let p = ResponseOnEventSubFunction::from(b ^ 0x80);
                assert_eq!(p.event_type, d.event_type);
                assert_eq!(p.storage_state, d.storage_state);
                assert_eq!(p.suppress_pos_rsp_msg, !d.suppress_pos_rsp_msg);
            }
        }

        #[test]
        fn sub_function_explicit_decodes() {
            use ResponseOnEventType as T;
            assert_eq!(
                ResponseOnEventSubFunction::from(0x45),
                sub(
                    ResponseOnEventTypeByte::Standard(T::StartResponseOnEvent),
                    true,
                    false
                )
            );
            assert_eq!(
                ResponseOnEventSubFunction::from(0x81),
                sub(
                    ResponseOnEventTypeByte::Standard(T::OnDtcStatusChange),
                    false,
                    true
                )
            );
            assert_eq!(
                ResponseOnEventSubFunction::from(0x0A),
                sub(ResponseOnEventTypeByte::Extended(0x0A), false, false)
            );
        }

        #[test]
        fn sub_function_extended_masking() {
            use crate::utils::ByteWrapper::Extended;
            assert_eq!(u8::from(sub(Extended(0xFF), false, false)), 0x3F);
            assert_eq!(u8::from(sub(Extended(0xCA), false, false)), 0x0A);
            assert_eq!(u8::from(sub(Extended(0xCA), true, false)), 0x4A);
            assert_eq!(u8::from(sub(Extended(0xCA), false, true)), 0x8A);
        }

        #[test]
        fn sub_function_default() {
            let d = ResponseOnEventSubFunction::default();
            assert_eq!(
                d.event_type,
                ResponseOnEventTypeByte::Standard(ResponseOnEventType::StopResponseOnEvent)
            );
            assert!(!d.storage_state);
            assert!(!d.suppress_pos_rsp_msg);
            assert_eq!(u8::from(d), 0x00);
        }

        #[test]
        fn sub_function_from_event_type() {
            use ResponseOnEventType as T;
            for v in [
                T::StopResponseOnEvent,
                T::OnDtcStatusChange,
                T::OnChangeOfDataIdentifier,
                T::ReportActivatedEvents,
                T::StartResponseOnEvent,
                T::ClearResponseOnEvent,
                T::OnComparisonOfValues,
            ] {
                let s = ResponseOnEventSubFunction::from(v);
                assert_eq!(s, sub(ResponseOnEventTypeByte::Standard(v), false, false));
                assert_eq!(u8::from(s), v as u8);
            }
        }

        #[test]
        fn sub_function_from_event_type_byte() {
            use ResponseOnEventTypeByte as B;
            let std = B::Standard(ResponseOnEventType::OnDtcStatusChange);
            assert_eq!(
                ResponseOnEventSubFunction::from(std),
                sub(std, false, false)
            );
            let ext = B::Extended(0x0A);
            let s = ResponseOnEventSubFunction::from(ext);
            assert_eq!(s, sub(ext, false, false));
            assert_eq!(u8::from(s), 0x0A);
        }

        #[test]
        fn sub_function_builders() {
            let base = ResponseOnEventSubFunction::from(ResponseOnEventType::StartResponseOnEvent);
            let s = base.with_storage_state(true);
            assert!(s.storage_state);
            assert!(!s.suppress_pos_rsp_msg);
            assert_eq!(u8::from(s), 0x45);
            let s = s.with_storage_state(false);
            assert_eq!(s, base);

            let p = base.with_suppress_pos_rsp_msg(true);
            assert!(!p.storage_state);
            assert!(p.suppress_pos_rsp_msg);
            assert_eq!(u8::from(p), 0x85);
            assert_eq!(p.with_suppress_pos_rsp_msg(false), base);

            let both = base
                .with_storage_state(true)
                .with_suppress_pos_rsp_msg(true);
            assert_eq!(u8::from(both), 0xC5);
            assert_eq!(
                both.with_storage_state(false)
                    .with_suppress_pos_rsp_msg(false),
                base
            );
        }

        #[test]
        fn sub_function_const_builders() {
            const X: ResponseOnEventSubFunction = ResponseOnEventSubFunction::new(
                ResponseOnEventTypeByte::Standard(ResponseOnEventType::StartResponseOnEvent),
            )
            .with_storage_state(true)
            .with_suppress_pos_rsp_msg(true);
            assert_eq!(u8::from(X), 0xC5);
        }

        #[test]
        #[cfg(feature = "bin-proto")]
        #[allow(clippy::unwrap_used)]
        fn sub_function_bin_proto_round_trip() {
            for byte in 0x00_u8..=0xFF {
                let v = ResponseOnEventSubFunction::from(byte);
                let mut buf = [0; 1];
                assert_eq!(
                    1,
                    bin_proto::BitEncodeExt::encode_bytes_buf::<bin_proto::BigEndian>(&v, &mut buf)
                        .unwrap()
                );
                assert_eq!(byte, buf[0]);
                assert_eq!(
                    v,
                    <ResponseOnEventSubFunction as bin_proto::BitDecodeExt>::decode_all_bytes::<
                        bin_proto::BigEndian,
                    >(&[byte])
                    .unwrap()
                );
            }
        }

        #[test]
        #[cfg(feature = "serde")]
        #[allow(clippy::unwrap_used)]
        fn sub_function_serde_json() {
            let v = ResponseOnEventSubFunction::from(0x45);
            let json = serde_json::to_string(&v).unwrap();
            assert_eq!(
                json,
                r#"{"event_type":{"Standard":"StartResponseOnEvent"},"storage_state":true,"suppress_pos_rsp_msg":false}"#
            );
            assert_eq!(
                serde_json::from_str::<ResponseOnEventSubFunction>(&json).unwrap(),
                v
            );
            let v = ResponseOnEventSubFunction::from(0xCA);
            let json = serde_json::to_string(&v).unwrap();
            assert_eq!(
                json,
                r#"{"event_type":{"Extended":10},"storage_state":true,"suppress_pos_rsp_msg":true}"#
            );
            assert_eq!(
                serde_json::from_str::<ResponseOnEventSubFunction>(&json).unwrap(),
                v
            );
        }

        /// The derived `defmt::Format` cannot be run on the host for a `Standard` event type (the
        /// nested enum derive hits the test-mode panic hook), so the layout is checked with an
        /// `Extended` event type. Interned indices are relative to `fetch_string_index()`.
        #[test]
        #[cfg(feature = "defmt")]
        fn sub_function_defmt_layout() {
            let _ = defmt::export::fetch_bytes();
            let base = defmt::export::fetch_string_index();
            // 0x4A: Extended(0x0A), storage true, suppress false
            defmt::export::fmt(&ResponseOnEventSubFunction::from(0x4A));
            let got = defmt::export::fetch_bytes();
            let [a0, a1] = base.to_le_bytes();
            let [b0, b1] = (base + 1).to_le_bytes();
            let [c0, c1] = (base + 2).to_le_bytes();
            let [d0, d1] = (base + 3).to_le_bytes();
            // struct format index, event_type sequence tag, "Extended(..)" index, "{=u8}" index,
            // event type byte, u16 sequence terminator, storage_state, suppress_pos_rsp_msg
            assert_eq!(
                got.as_slice(),
                &[a0, a1, b0, b1, c0, c1, d0, d1, 0x0A, 0, 0, 1, 0]
            );
        }
    }
}

#[cfg(test)]
mod edition_tests {
    use crate::{uds2006, uds2013, uds2020};

    #[test]
    fn editions() {
        // Removed in 2020
        assert!(uds2006::ResponseOnEventType::from_repr(0x02).is_some());
        assert!(uds2013::ResponseOnEventType::from_repr(0x02).is_some());
        assert!(uds2020::ResponseOnEventType::from_repr(0x02).is_none());
        // Added in 2020
        assert!(uds2013::ResponseOnEventType::from_repr(0x08).is_none());
        assert!(uds2020::ResponseOnEventType::from_repr(0x08).is_some());
        assert!(uds2020::ResponseOnEventType::from_repr(0x09).is_some());
        assert!(uds2020::ResponseOnEventType::from_repr(0x0A).is_none());
    }
}
