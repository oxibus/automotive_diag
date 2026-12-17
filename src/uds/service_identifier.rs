// SID ranges per edition (ISO 14229-1, "Service identifier values"). All editions use request SIDs
// `0x10..=0x3E | 0x83..=0x88`; the positive response SID is `SID | 0x40`.

/// Generates `$ed::ServiceIdentifier` with its range types, classifying against `$ed::UdsServiceRequest`.
/// Each `$variant($ty): $range` adds a range type and a variant holding it. All bytes not covered
/// by UDS, the negative response, or a listed range must match `$not_applicable` (checked by tests).
macro_rules! service_identifier {
    (
        $ed:ident, not_applicable: $not_applicable:pat,
        $( $(#[$meta:meta])* $variant:ident($ty:ident): $range:pat, )+
    ) => {
        pub(crate) mod $ed {
            use crate::$ed::{UdsServiceRequest, UdsServiceResponse};
            use crate::uds::NEGATIVE_RESPONSE_SID;

            $( range_type!($(#[$meta])* $ty(u8): $range); )+

            range_type!(
                /// An SID that is not applicable (unused by ISO 14229-1 and the documents it refers to).
                NotApplicableSid(u8): $not_applicable
            );

            range_type!(@impl
                /// An SID in a UDS request range (`0x10..=0x3E`, `0x83..=0x88`) that is not a
                /// [`UdsServiceRequest`].
                ReservedUdsRequestSid(u8)
            );
            impl ReservedUdsRequestSid {
                /// Returns `Some` if `value` is in a UDS request range but is not a [`UdsServiceRequest`].
                #[must_use]
                pub const fn new(value: u8) -> Option<Self> {
                    match value {
                        0x10..=0x3E | 0x83..=0x88 if UdsServiceRequest::from_repr(value).is_none() => {
                            Some(Self(value.to_be_bytes()))
                        }
                        _ => None,
                    }
                }
            }

            range_type!(@impl
                /// An SID in a UDS positive response range (`0x50..=0x7E`, `0xC3..=0xC8`) that is
                /// not a [`UdsServiceResponse`].
                ReservedUdsPositiveResponseSid(u8)
            );
            impl ReservedUdsPositiveResponseSid {
                /// Returns `Some` if `value` is in a UDS positive response range but is not a
                /// [`UdsServiceResponse`].
                #[must_use]
                pub const fn new(value: u8) -> Option<Self> {
                    match value {
                        0x50..=0x7E | 0xC3..=0xC8
                            if UdsServiceResponse::from_repr(value).is_none() =>
                        {
                            Some(Self(value.to_be_bytes()))
                        }
                        _ => None,
                    }
                }
            }

            /// The first byte of a diagnostic message, classified by its service identifier range.
            ///
            /// Every `u8` maps to exactly one variant and converts back to the same value. Bytes in
            /// a UDS range that do not belong to a [`UdsServiceRequest`] or [`UdsServiceResponse`] map to the `ReservedUds*`
            /// variants, so they are not lost. Values are ordered by their raw value. With `serde`,
            /// it is (de)serialized as the raw number.
            #[derive(Copy, Clone, PartialEq, Eq, Debug)]
            #[cfg_attr(feature = "defmt", derive(defmt::Format))]
            pub enum ServiceIdentifier {
                /// A request of a UDS service.
                Request(UdsServiceRequest),
                /// A positive response to a request of a UDS service (`SID | 0x40`).
                PositiveResponse(UdsServiceResponse),
                /// The negative response SID, `0x7F`.
                NegativeResponse,
                /// In a UDS request range, but not a [`UdsServiceRequest`].
                ReservedUdsRequest(ReservedUdsRequestSid),
                /// In a UDS positive response range, but not a [`UdsServiceResponse`].
                ReservedUdsPositiveResponse(ReservedUdsPositiveResponseSid),
                $( $(#[$meta])* $variant($ty), )+
                /// Not applicable: unused by ISO 14229-1.
                NotApplicable(NotApplicableSid),
            }

            impl ServiceIdentifier {
                /// Classify a raw SID byte. Every value maps to exactly one variant, so this
                /// cannot fail.
                #[must_use]
                pub const fn from_raw(value: u8) -> Self {
                    if value == NEGATIVE_RESPONSE_SID {
                        return Self::NegativeResponse;
                    }
                    if let Some(cmd) = UdsServiceRequest::from_repr(value) {
                        return Self::Request(cmd);
                    }
                    if let Some(resp) = UdsServiceResponse::from_repr(value) {
                        return Self::PositiveResponse(resp);
                    }
                    if let Some(v) = ReservedUdsRequestSid::new(value) {
                        return Self::ReservedUdsRequest(v);
                    }
                    if let Some(v) = ReservedUdsPositiveResponseSid::new(value) {
                        return Self::ReservedUdsPositiveResponse(v);
                    }
                    $(if let Some(v) = $ty::new(value) {
                        return Self::$variant(v);
                    })+
                    // All remaining values are exactly the `NotApplicableSid` range (checked by tests).
                    Self::NotApplicable(NotApplicableSid([value]))
                }

                /// Returns the raw SID byte.
                #[must_use]
                pub const fn get(self) -> u8 {
                    match self {
                        Self::Request(c) => c as u8,
                        Self::PositiveResponse(r) => r.to_repr(),
                        Self::NegativeResponse => NEGATIVE_RESPONSE_SID,
                        Self::ReservedUdsRequest(v) => v.get(),
                        Self::ReservedUdsPositiveResponse(v) => v.get(),
                        $(Self::$variant(v) => v.get(),)+
                        Self::NotApplicable(v) => v.get(),
                    }
                }
            }

            impl From<u8> for ServiceIdentifier {
                fn from(value: u8) -> Self {
                    Self::from_raw(value)
                }
            }

            impl From<ServiceIdentifier> for u8 {
                fn from(value: ServiceIdentifier) -> Self {
                    value.get()
                }
            }

            impl PartialOrd for ServiceIdentifier {
                fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                    Some(self.cmp(other))
                }
            }

            impl Ord for ServiceIdentifier {
                fn cmp(&self, other: &Self) -> core::cmp::Ordering {
                    self.get().cmp(&other.get())
                }
            }

            impl core::hash::Hash for ServiceIdentifier {
                fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
                    self.get().hash(state);
                }
            }

            #[cfg(feature = "serde")]
            impl serde::Serialize for ServiceIdentifier {
                fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    self.get().serialize(serializer)
                }
            }

            #[cfg(feature = "serde")]
            impl<'de> serde::Deserialize<'de> for ServiceIdentifier {
                fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    <u8 as serde::Deserialize>::deserialize(deserializer).map(Self::from_raw)
                }
            }

            #[cfg(feature = "bin-proto")]
            impl<E: bin_proto::Endianness, Ctx> bin_proto::BitEncode<E, Ctx> for ServiceIdentifier {
                fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, (): ()) -> bin_proto::Result<()>
                where
                    W: bin_proto::BitWrite + ?Sized,
                {
                    <u8 as bin_proto::BitEncode<E, _>>::encode(&self.get(), write, ctx, ())
                }
            }

            #[cfg(feature = "bin-proto")]
            impl<E: bin_proto::Endianness, Ctx> bin_proto::BitDecode<E, Ctx> for ServiceIdentifier {
                fn decode<R>(read: &mut R, ctx: &mut Ctx, (): ()) -> bin_proto::Result<Self>
                where
                    R: bin_proto::BitRead + ?Sized,
                {
                    <u8 as bin_proto::BitDecode<E, _>>::decode(read, ctx, ()).map(Self::from_raw)
                }
            }

            #[cfg(test)]
            mod tests {
                use super::*;

                #[test]
                fn round_trip_and_unique_range() {
                    for value in 0..=u8::MAX {
                        let sid = ServiceIdentifier::from(value);
                        assert_eq!(value, sid.get());
                        assert_eq!(value, u8::from(sid));
                        let matches = [
                            matches!(
                                sid,
                                ServiceIdentifier::Request(_)
                                    | ServiceIdentifier::PositiveResponse(_)
                                    | ServiceIdentifier::NegativeResponse
                            ),
                            ReservedUdsRequestSid::new(value).is_some(),
                            ReservedUdsPositiveResponseSid::new(value).is_some(),
                            $($ty::new(value).is_some(),)+
                            NotApplicableSid::new(value).is_some(),
                        ];
                        let count = matches.iter().filter(|m| **m).count();
                        assert_eq!(1, count, "{value:#04X} matches {count} classes");
                    }
                }

                #[test]
                #[cfg(feature = "std")]
                fn traits() {
                    use std::hash::BuildHasher as _;
                    let state = std::hash::RandomState::new();
                    for value in 0..=u8::MAX {
                        let sid = ServiceIdentifier::from(value);
                        assert_eq!(state.hash_one(value), state.hash_one(sid));
                        assert_eq!(Some(core::cmp::Ordering::Equal), sid.partial_cmp(&sid));
                        #[cfg(feature = "serde")]
                        {
                            let json = serde_json::to_string(&sid).unwrap();
                            assert_eq!(value.to_string(), json);
                            assert_eq!(sid, serde_json::from_str(&json).unwrap());
                        }
                        #[cfg(feature = "bin-proto")]
                        {
                            use bin_proto::{BigEndian, BitDecodeExt as _, BitEncodeExt as _};
                            let mut buf = [0_u8; 1];
                            assert_eq!(1, sid.encode_bytes_buf::<BigEndian>(&mut buf).unwrap());
                            assert_eq!([value], buf);
                            assert_eq!(sid, ServiceIdentifier::decode_all_bytes::<BigEndian>(&buf).unwrap());
                        }
                    }
                }
            }
        }
    };
}

service_identifier!(
    uds2006,
    not_applicable: 0x3F | 0x80..=0x82 | 0xBF..=0xC2 | 0xFF,
    /// An emissions-specific (OBD, ISO 15031-5) request SID: `0x00..=0x0F`.
    EmissionsSpecificServiceRequest(EmissionsSpecificServiceRequest): 0x00..=0x0F,
    /// An emissions-specific (OBD, ISO 15031-5) positive response SID: `0x40..=0x4F`.
    EmissionsSpecificServicePositiveResponse(EmissionsSpecificServicePositiveResponse): 0x40..=0x4F,
    /// A request SID reserved for future expansion: `0x89..=0x9F`.
    FutureRequest(FutureRequestSid): 0x89..=0x9F,
    /// A positive response SID reserved for future expansion: `0xC9..=0xDF`.
    FuturePositiveResponse(FuturePositiveResponseSid): 0xC9..=0xDF,
    /// A vehicle manufacturer specific request SID: `0xA0..=0xB9`.
    VehicleManufacturerServiceRequest(VehicleManufacturerServiceRequest): 0xA0..=0xB9,
    /// A vehicle manufacturer specific positive response SID: `0xE0..=0xF9`.
    VehicleManufacturerServicePositiveResponse(VehicleManufacturerServicePositiveResponse): 0xE0..=0xF9,
    /// A system supplier specific request SID: `0xBA..=0xBE`.
    SystemSupplierServiceRequest(SystemSupplierServiceRequest): 0xBA..=0xBE,
    /// A system supplier specific positive response SID: `0xFA..=0xFE`.
    SystemSupplierServicePositiveResponse(SystemSupplierServicePositiveResponse): 0xFA..=0xFE,
);

// The 2013 table does not list the OBD ranges; they follow the 2006 and 2020 editions.
service_identifier!(
    uds2013,
    not_applicable: 0x00 | 0x3F | 0x40 | 0x80..=0x82 | 0x89..=0xB9 | 0xBF..=0xC2 | 0xC9..=0xF9 | 0xFF,
    /// An emissions-specific (OBD, ISO 15031-5) request SID: `0x01..=0x0F`.
    EmissionsSpecificServiceRequest(EmissionsSpecificServiceRequest): 0x01..=0x0F,
    /// An emissions-specific (OBD, ISO 15031-5) positive response SID: `0x41..=0x4F`.
    EmissionsSpecificServicePositiveResponse(EmissionsSpecificServicePositiveResponse): 0x41..=0x4F,
    /// A system supplier specific request SID: `0xBA..=0xBE`.
    SystemSupplierServiceRequest(SystemSupplierServiceRequest): 0xBA..=0xBE,
    /// A system supplier specific positive response SID: `0xFA..=0xFE`.
    SystemSupplierServicePositiveResponse(SystemSupplierServicePositiveResponse): 0xFA..=0xFE,
);

service_identifier!(
    uds2020,
    not_applicable: 0x00 | 0x3F | 0x40 | 0x80..=0x82 | 0x89..=0xB9 | 0xBF..=0xC2 | 0xC9..=0xF9 | 0xFF,
    /// An emissions-specific (OBD, ISO 15031-5) request SID: `0x01..=0x0F`.
    EmissionsSpecificServiceRequest(EmissionsSpecificServiceRequest): 0x01..=0x0F,
    /// An emissions-specific (OBD, ISO 15031-5) positive response SID: `0x41..=0x4F`.
    EmissionsSpecificServicePositiveResponse(EmissionsSpecificServicePositiveResponse): 0x41..=0x4F,
    /// A system supplier specific request SID: `0xBA..=0xBE`.
    SystemSupplierServiceRequest(SystemSupplierServiceRequest): 0xBA..=0xBE,
    /// A system supplier specific positive response SID: `0xFA..=0xFE`.
    SystemSupplierServicePositiveResponse(SystemSupplierServicePositiveResponse): 0xFA..=0xFE,
);

#[cfg(test)]
mod tests {
    use crate::{uds2006, uds2013, uds2020};

    #[test]
    fn uds2020() {
        use uds2020::{ServiceIdentifier as S, UdsServiceRequest as C, UdsServiceResponse as R};
        assert_eq!(S::Request(C::DiagnosticSessionControl), S::from(0x10));
        assert_eq!(S::Request(C::Authentication), S::from(0x29));
        assert_eq!(S::PositiveResponse(R::EcuReset), S::from(0x51));
        assert_eq!(S::PositiveResponse(R::LinkControl), S::from(0xC7));
        assert_eq!(S::NegativeResponse, S::from(0x7F));
        for v in [0x12, 0x83, 0x88] {
            assert!(matches!(S::from(v), S::ReservedUdsRequest(_)), "{v:#04X}");
        }
        for v in [0x52, 0xC3, 0xC8] {
            assert!(
                matches!(S::from(v), S::ReservedUdsPositiveResponse(_)),
                "{v:#04X}"
            );
        }
        for v in [0x00, 0x40, 0x89, 0xA0, 0xE0] {
            assert!(matches!(S::from(v), S::NotApplicable(_)), "{v:#04X}");
        }
        assert!(S::from(0x12) < S::from(0x13));
    }

    #[test]
    fn uds2013() {
        use uds2013::{ServiceIdentifier as S, UdsServiceRequest as C};
        assert_eq!(S::Request(C::AccessTimingParameter), S::from(0x83));
        assert_eq!(S::Request(C::RequestFileTransfer), S::from(0x38));
        assert!(matches!(S::from(0x29), S::ReservedUdsRequest(_)));
    }

    #[test]
    fn uds2006() {
        use uds2006::{ServiceIdentifier as S, UdsServiceResponse as R};
        assert_eq!(S::PositiveResponse(R::AccessTimingParameter), S::from(0xC3));
        assert!(matches!(S::from(0x38), S::ReservedUdsRequest(_)));
        assert!(matches!(
            S::from(0x00),
            S::EmissionsSpecificServiceRequest(_)
        ));
        assert!(matches!(
            S::from(0x40),
            S::EmissionsSpecificServicePositiveResponse(_)
        ));
        assert!(matches!(S::from(0x89), S::FutureRequest(_)));
        assert!(matches!(S::from(0xDF), S::FuturePositiveResponse(_)));
        assert!(matches!(
            S::from(0xA0),
            S::VehicleManufacturerServiceRequest(_)
        ));
        assert!(matches!(
            S::from(0xF9),
            S::VehicleManufacturerServicePositiveResponse(_)
        ));
        assert!(matches!(S::from(0xBA), S::SystemSupplierServiceRequest(_)));
        assert!(matches!(
            S::from(0xFE),
            S::SystemSupplierServicePositiveResponse(_)
        ));
    }

    #[test]
    #[cfg(feature = "std")]
    fn debug() {
        assert_eq!(
            "EmissionsSpecificServiceRequest(EmissionsSpecificServiceRequest(0x01))",
            format!("{:?}", uds2020::ServiceIdentifier::from(1))
        );
    }
}
