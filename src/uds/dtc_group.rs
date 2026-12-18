use core::cmp::Ordering;
use core::fmt;

enum_impls!(uds, FunctionalGroupIdentifier, u8);
assert_display_hash!(FunctionalGroupIdentifier, @"11244748499597618912");
bin_proto_wrapper_test!(
    uds,
    FunctionalGroupIdentifier,
    FunctionalGroupIdentifierByte
);
python_test!(uds, FunctionalGroupIdentifier, Emissions, Safety);

range_enum! {
    /// Any functional group identifier byte: either a [`FunctionalGroupIdentifier`] defined by
    /// ISO 14229-1:2020 Annex D.1, or a value of one of its reserved or legislative ranges.
    pub enum FunctionalGroupIdentifierByte(u8) {
        /// A functional group defined by ISO 14229-1
        Standard(FunctionalGroupIdentifier),
        /// Legislative system groups: `0xD1..=0xDF`
        Legislative(LegislativeFunctionalGroup) = 0xD1..=0xDF,
        /// Reserved by ISO/SAE: `0x00..=0x32`, `0x34..=0xCF`, `0xE0..=0xFD`, `0xFF`
        else IsoSaeReserved(IsoSaeReservedFunctionalGroup),
    }
}

/// Functional group identifier: the lowest byte of a 3-byte `groupOfDTC` whose upper two bytes
/// are `0xFFFF`, see [`DtcGroup::Functional`].
///
/// Defined in ISO 14229-1:2020 Annex D.1, Table D.1.
///
/// Use [`FunctionalGroupIdentifierByte`] to represent any byte, including the ISO/SAE reserved and
/// legislative (`0xD1..=0xDF`) values.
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
pub enum FunctionalGroupIdentifier {
    /// Emissions-system group of DTCs
    Emissions = 0x33,
    /// Safety-system group of DTCs
    Safety = 0xD0,
    /// VOBD-system group of DTCs
    Vobd = 0xFE,
}

range_type!(
    /// The `0xFF_FF00..=0xFF_FFFE` range of [`DtcGroup::Functional`], holding its lowest byte:
    /// a functional group identifier other than `0xFF` (`0xFF_FFFF` is [`DtcGroup::All`]).
    FunctionalDtcGroup(u8): 0x00..=0xFE
);

impl FunctionalDtcGroup {
    /// The functional group identifier (the lowest byte of the `groupOfDTC`).
    #[must_use]
    pub const fn identifier(self) -> FunctionalGroupIdentifierByte {
        FunctionalGroupIdentifierByte::from_raw(self.get())
    }
}

range_type!(
    /// The `0x00_0000..=0x00_00FF` range of [`DtcGroup::IsoSaeReserved`].
    IsoSaeReservedDtcGroup(u32): 0x00_0000..=0x00_00FF
);

range_type!(
    /// The `0x00_0100..=0xFF_FEFF` range of [`DtcGroup::VehicleManufacturerSpecific`].
    VehicleManufacturerSpecificDtcGroup(u32): 0x00_0100..=0xFF_FEFF
);

/// A 3-byte `groupOfDTC`, as used by
/// [`UdsServiceRequest::ClearDiagnosticInformation`](crate::uds2020::UdsServiceRequest::ClearDiagnosticInformation).
///
/// Defined in ISO 14229-1:2020 Annex D.1, Table D.1. Every 24-bit value maps to exactly one variant,
/// and converts back to the same value. Values are ordered by their numeric value.
///
/// ```
/// use automotive_diag::uds::{DtcGroup, FunctionalGroupIdentifier};
///
/// assert_eq!(DtcGroup::from_be_bytes([0xFF, 0xFF, 0xFF]), DtcGroup::All);
/// assert_eq!(DtcGroup::new(0xFF_FF33), Some(DtcGroup::EMISSIONS));
/// assert_eq!(DtcGroup::from(FunctionalGroupIdentifier::Emissions), DtcGroup::EMISSIONS);
/// assert_eq!(DtcGroup::EMISSIONS.to_be_bytes(), [0xFF, 0xFF, 0x33]);
/// assert!(matches!(DtcGroup::from_be_bytes([0x12, 0x34, 0x56]), DtcGroup::VehicleManufacturerSpecific(_)));
/// assert_eq!(DtcGroup::new(0x0100_0000), None);
/// ```
///
/// Not `#[non_exhaustive]`: every value already has a variant, so a new standard range would
/// reclassify values and ship in a breaking release anyway.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub enum DtcGroup {
    /// Reserved by ISO/SAE: `0x00_0000..=0x00_00FF`
    IsoSaeReserved(IsoSaeReservedDtcGroup),
    /// Vehicle manufacturer specific: `0x00_0100..=0xFF_FEFF`
    VehicleManufacturerSpecific(VehicleManufacturerSpecificDtcGroup),
    /// Functional group of DTCs: `0xFF_FF00..=0xFF_FFFE`, see [`FunctionalDtcGroup::identifier`]
    Functional(FunctionalDtcGroup),
    /// All groups of DTCs: `0xFF_FFFF`
    All,
}

impl DtcGroup {
    /// Emissions-system group of DTCs: `0xFF_FF33`
    pub const EMISSIONS: Self = Self::Functional(FunctionalDtcGroup([
        FunctionalGroupIdentifier::Emissions as u8,
    ]));
    /// Safety-system group of DTCs: `0xFF_FFD0`
    pub const SAFETY: Self =
        Self::Functional(FunctionalDtcGroup(
            [FunctionalGroupIdentifier::Safety as u8],
        ));
    /// VOBD-system group of DTCs: `0xFF_FFFE`
    pub const VOBD: Self =
        Self::Functional(FunctionalDtcGroup([FunctionalGroupIdentifier::Vobd as u8]));

    /// Convert a 3-byte big-endian `groupOfDTC`. Every value maps to exactly one variant.
    #[must_use]
    pub const fn from_be_bytes(bytes: [u8; 3]) -> Self {
        match bytes {
            [0x00, 0x00, low] => Self::IsoSaeReserved(IsoSaeReservedDtcGroup([0, 0, 0, low])),
            [0xFF, 0xFF, 0xFF] => Self::All,
            [0xFF, 0xFF, low] => Self::Functional(FunctionalDtcGroup([low])),
            [a, b, c] => {
                Self::VehicleManufacturerSpecific(VehicleManufacturerSpecificDtcGroup([0, a, b, c]))
            }
        }
    }

    /// Convert a `u32` value, or return `None` if it does not fit in 24 bits.
    #[must_use]
    pub const fn new(value: u32) -> Option<Self> {
        match value.to_be_bytes() {
            [0, a, b, c] => Some(Self::from_be_bytes([a, b, c])),
            _ => None,
        }
    }

    /// The 3-byte big-endian `groupOfDTC`.
    #[must_use]
    pub const fn to_be_bytes(self) -> [u8; 3] {
        let [_, a, b, c] = self.get().to_be_bytes();
        [a, b, c]
    }

    /// The `groupOfDTC` as a `u32` in the `0x00_0000..=0xFF_FFFF` range.
    #[must_use]
    pub const fn get(self) -> u32 {
        match self {
            Self::IsoSaeReserved(v) => v.get(),
            Self::VehicleManufacturerSpecific(v) => v.get(),
            Self::Functional(v) => 0xFF_FF00 | v.get() as u32,
            Self::All => 0xFF_FFFF,
        }
    }
}

impl From<[u8; 3]> for DtcGroup {
    fn from(bytes: [u8; 3]) -> Self {
        Self::from_be_bytes(bytes)
    }
}

impl From<DtcGroup> for [u8; 3] {
    fn from(value: DtcGroup) -> Self {
        value.to_be_bytes()
    }
}

impl TryFrom<u32> for DtcGroup {
    type Error = &'static str;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::new(value).ok_or("bad DtcGroup")
    }
}

impl From<DtcGroup> for u32 {
    fn from(value: DtcGroup) -> Self {
        value.get()
    }
}

impl From<FunctionalGroupIdentifier> for DtcGroup {
    fn from(value: FunctionalGroupIdentifier) -> Self {
        // All standardized identifiers are below 0xFF, see the `functional_identifiers` test
        Self::Functional(FunctionalDtcGroup([value as u8]))
    }
}

impl From<IsoSaeReservedDtcGroup> for DtcGroup {
    fn from(value: IsoSaeReservedDtcGroup) -> Self {
        Self::IsoSaeReserved(value)
    }
}

impl From<VehicleManufacturerSpecificDtcGroup> for DtcGroup {
    fn from(value: VehicleManufacturerSpecificDtcGroup) -> Self {
        Self::VehicleManufacturerSpecific(value)
    }
}

impl From<FunctionalDtcGroup> for DtcGroup {
    fn from(value: FunctionalDtcGroup) -> Self {
        Self::Functional(value)
    }
}

impl PartialOrd for DtcGroup {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DtcGroup {
    fn cmp(&self, other: &Self) -> Ordering {
        self.get().cmp(&other.get())
    }
}

impl fmt::Debug for DtcGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IsoSaeReserved(_) => write!(f, "IsoSaeReserved({:#08X})", self.get()),
            Self::VehicleManufacturerSpecific(_) => {
                write!(f, "VehicleManufacturerSpecific({:#08X})", self.get())
            }
            Self::Functional(v) => write!(f, "Functional({:?})", v.identifier()),
            Self::All => f.write_str("All"),
        }
    }
}

#[cfg(feature = "defmt")]
impl defmt::Format for DtcGroup {
    fn format(&self, fmt: defmt::Formatter) {
        match self {
            Self::IsoSaeReserved(_) => defmt::write!(fmt, "IsoSaeReserved({:#X})", self.get()),
            Self::VehicleManufacturerSpecific(_) => {
                defmt::write!(fmt, "VehicleManufacturerSpecific({:#X})", self.get());
            }
            Self::Functional(v) => defmt::write!(fmt, "Functional({})", v.identifier()),
            Self::All => defmt::write!(fmt, "All"),
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for DtcGroup {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.get().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for DtcGroup {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <u32 as serde::Deserialize>::deserialize(deserializer)?;
        Self::new(value).ok_or_else(|| <D::Error as serde::de::Error>::custom("bad DtcGroup"))
    }
}

#[cfg(feature = "bin-proto")]
impl<E: bin_proto::Endianness, Ctx> bin_proto::BitEncode<E, Ctx> for DtcGroup {
    fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, (): ()) -> bin_proto::Result<()>
    where
        W: bin_proto::BitWrite + ?Sized,
    {
        // `groupOfDTC` is always big-endian, regardless of `E`
        for byte in self.to_be_bytes() {
            <u8 as bin_proto::BitEncode<E, _>>::encode(&byte, write, ctx, ())?;
        }
        Ok(())
    }
}

#[cfg(feature = "bin-proto")]
impl<E: bin_proto::Endianness, Ctx> bin_proto::BitDecode<E, Ctx> for DtcGroup {
    fn decode<R>(read: &mut R, ctx: &mut Ctx, (): ()) -> bin_proto::Result<Self>
    where
        R: bin_proto::BitRead + ?Sized,
    {
        let mut bytes = [0; 3];
        for byte in &mut bytes {
            *byte = <u8 as bin_proto::BitDecode<E, _>>::decode(read, ctx, ())?;
        }
        Ok(Self::from_be_bytes(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every 24-bit value maps to exactly one variant and converts back without loss.
    #[test]
    fn partition() {
        for value in 0..=0xFF_FFFF_u32 {
            let group = DtcGroup::new(value).unwrap();
            assert_eq!(value, group.get(), "{value:#08X} → {group:?}");
            let [_, a, b, c] = value.to_be_bytes();
            assert_eq!(group, DtcGroup::from([a, b, c]));
            assert_eq!([a, b, c], <[u8; 3]>::from(group));
            assert_eq!(Ok(group), DtcGroup::try_from(value));
            let in_range = [
                value <= 0xFF,
                VehicleManufacturerSpecificDtcGroup::new(value).is_some(),
                (0xFF_FF00..=0xFF_FFFE).contains(&value),
                value == 0xFF_FFFF,
            ];
            assert_eq!(1, in_range.iter().filter(|v| **v).count(), "{value:#08X}");
        }
        assert_eq!(None, DtcGroup::new(0x0100_0000));
        assert!(DtcGroup::try_from(u32::MAX).is_err());
    }

    #[test]
    fn functional_identifiers() {
        for value in 0..=0xFF_u8 {
            let group = DtcGroup::from_be_bytes([0xFF, 0xFF, value]);
            match FunctionalGroupIdentifier::from_repr(value) {
                Some(id) => {
                    assert_ne!(0xFF, value);
                    assert_eq!(group, DtcGroup::from(id));
                    let v = FunctionalDtcGroup::new(value).unwrap();
                    assert_eq!(DtcGroup::Functional(v), group);
                    assert_eq!(FunctionalGroupIdentifierByte::Standard(id), v.identifier());
                    assert_eq!(group, DtcGroup::from(v));
                }
                None if value == 0xFF => assert_eq!(DtcGroup::All, group),
                None => assert!(matches!(group, DtcGroup::Functional(_))),
            }
        }
        assert_eq!(DtcGroup::EMISSIONS.get(), 0xFF_FF33);
        assert_eq!(DtcGroup::SAFETY.get(), 0xFF_FFD0);
        assert_eq!(DtcGroup::VOBD.get(), 0xFF_FFFE);
        assert_eq!(None, FunctionalDtcGroup::new(0xFF));
    }

    #[test]
    fn ordering_and_conversions() {
        let vms = VehicleManufacturerSpecificDtcGroup::new(0x12_3456).unwrap();
        let reserved = IsoSaeReservedDtcGroup::new(0x12).unwrap();
        assert_eq!(DtcGroup::IsoSaeReserved(reserved), DtcGroup::from(reserved));
        assert_eq!(
            DtcGroup::VehicleManufacturerSpecific(vms),
            DtcGroup::from(vms)
        );
        assert_eq!(0x12_3456, u32::from(DtcGroup::from(vms)));
        assert!(DtcGroup::from_be_bytes([0, 0, 0xFF]) < DtcGroup::from(vms));
        assert!(DtcGroup::from(vms) < DtcGroup::EMISSIONS);
        assert!(DtcGroup::VOBD < DtcGroup::All);
    }

    #[test]
    #[cfg(feature = "std")]
    fn debug() {
        let fmt = |value: u32| format!("{:?}", DtcGroup::new(value).unwrap());
        assert_eq!("IsoSaeReserved(0x000012)", fmt(0x00_0012));
        assert_eq!("VehicleManufacturerSpecific(0x123456)", fmt(0x12_3456));
        assert_eq!("Functional(Emissions)", fmt(0xFF_FF33));
        assert_eq!("Functional(Legislative(0xD1))", fmt(0xFF_FFD1));
        assert_eq!("Functional(IsoSaeReserved(0x00))", fmt(0xFF_FF00));
        assert_eq!("All", fmt(0xFF_FFFF));
    }

    #[test]
    #[cfg(all(feature = "defmt", feature = "std"))]
    fn defmt() {
        for value in [0x00_0012, 0x12_3456, 0xFF_FF33, 0xFF_FFFF] {
            let _ = defmt::export::fetch_bytes();
            defmt::Format::format(
                &DtcGroup::new(value).unwrap(),
                defmt::export::make_formatter(),
            );
            assert!(!defmt::export::fetch_bytes().is_empty(), "{value:#08X}");
        }
        // A range type sends only its raw `u32` value
        let _ = defmt::export::fetch_bytes();
        defmt::export::fmt(&VehicleManufacturerSpecificDtcGroup::new(0x12_3456).unwrap());
        let bytes = defmt::export::fetch_bytes();
        assert!(
            bytes.windows(4).any(|w| w == [0x56, 0x34, 0x12, 0]),
            "{bytes:?}"
        );
    }

    #[test]
    #[cfg(all(feature = "serde", feature = "std"))]
    fn serde() {
        assert_eq!(
            "16777011",
            serde_json::to_string(&DtcGroup::EMISSIONS).unwrap()
        );
        assert_eq!(
            DtcGroup::EMISSIONS,
            serde_json::from_str("16777011").unwrap()
        );
        assert!(serde_json::from_str::<DtcGroup>("16777216").is_err());
        assert!(serde_json::from_str::<DtcGroup>("\"x\"").is_err());
    }

    #[test]
    #[cfg(feature = "bin-proto")]
    fn bin_proto() {
        use bin_proto::{BitDecodeExt as _, BitEncodeExt as _};

        for value in [0x00_0012, 0x12_3456, 0xFF_FF33, 0xFF_FFFF] {
            let group = DtcGroup::new(value).unwrap();
            let mut buf = [0; 3];
            assert_eq!(
                3,
                group
                    .encode_bytes_buf::<bin_proto::LittleEndian>(&mut buf)
                    .unwrap()
            );
            assert_eq!(group.to_be_bytes(), buf);
            assert_eq!(
                group,
                DtcGroup::decode_all_bytes::<bin_proto::LittleEndian>(&buf).unwrap()
            );
        }
        let group = DtcGroup::EMISSIONS;
        assert!(group
            .encode_bytes_buf::<bin_proto::LittleEndian>(&mut [0; 2])
            .is_err());
        assert!(DtcGroup::decode_all_bytes::<bin_proto::LittleEndian>(&[0; 2]).is_err());
    }
}
