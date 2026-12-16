/// Classification of a 16-bit `DoIP` logical address, as per ISO 13400-2:2019, Table 2
/// ("Logical address ranges"). Every `u16` maps to exactly one variant, and converts back to
/// the same value.
///
/// Values are ordered by their numeric value. With `serde`, it is (de)serialized as the raw
/// number, not as a variant name.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum LogicalAddress {
    /// Reserved by ISO/SAE: `0x0000`, `0x8000..=0xDFFF` and `0xF000..=0xFFFF`
    IsoSaeReserved(u16),
    /// Vehicle manufacturer specific: `0x0001..=0x0DFF` and `0x1000..=0x7FFF`
    VehicleManufacturerSpecific(u16),
    /// External legislated diagnostic test equipment (OBD/WWH-OBD tester): `0x0E00..=0x0E7F`
    ExternalLegislatedTestEquipment(u16),
    /// External vehicle manufacturer specific diagnostic test equipment: `0x0E80..=0x0EFF`
    ExternalVehicleManufacturerTestEquipment(u16),
    /// Internal (on-board) data collection / diagnostic equipment: `0x0F00..=0x0F7F`
    InternalDataCollection(u16),
    /// External (off-board) data collection equipment: `0x0F80..=0x0FFF`
    ExternalDataCollection(u16),
    /// Functional group address reserved by ISO/SAE, e.g. for WWH-OBD: `0xE000..=0xE3FF`
    IsoSaeFunctional(u16),
    /// Vehicle manufacturer specific functional group address: `0xE400..=0xEFFF`
    VehicleManufacturerFunctional(u16),
}

impl LogicalAddress {
    /// Classify a raw logical address. Every value maps to exactly one variant.
    #[must_use]
    pub const fn from_raw(value: u16) -> Self {
        match value {
            0x0001..=0x0DFF | 0x1000..=0x7FFF => Self::VehicleManufacturerSpecific(value),
            0x0E00..=0x0E7F => Self::ExternalLegislatedTestEquipment(value),
            0x0E80..=0x0EFF => Self::ExternalVehicleManufacturerTestEquipment(value),
            0x0F00..=0x0F7F => Self::InternalDataCollection(value),
            0x0F80..=0x0FFF => Self::ExternalDataCollection(value),
            0xE000..=0xE3FF => Self::IsoSaeFunctional(value),
            0xE400..=0xEFFF => Self::VehicleManufacturerFunctional(value),
            0x0000 | 0x8000..=0xDFFF | 0xF000..=0xFFFF => Self::IsoSaeReserved(value),
        }
    }

    /// Returns the raw address.
    #[must_use]
    pub const fn get(self) -> u16 {
        match self {
            Self::IsoSaeReserved(v)
            | Self::VehicleManufacturerSpecific(v)
            | Self::ExternalLegislatedTestEquipment(v)
            | Self::ExternalVehicleManufacturerTestEquipment(v)
            | Self::InternalDataCollection(v)
            | Self::ExternalDataCollection(v)
            | Self::IsoSaeFunctional(v)
            | Self::VehicleManufacturerFunctional(v) => v,
        }
    }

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

impl From<u16> for LogicalAddress {
    fn from(value: u16) -> Self {
        Self::from_raw(value)
    }
}

impl From<LogicalAddress> for u16 {
    fn from(value: LogicalAddress) -> Self {
        value.get()
    }
}

impl PartialOrd for LogicalAddress {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for LogicalAddress {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.get().cmp(&other.get())
    }
}

impl core::fmt::Debug for LogicalAddress {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let name = match self {
            Self::IsoSaeReserved(_) => "IsoSaeReserved",
            Self::VehicleManufacturerSpecific(_) => "VehicleManufacturerSpecific",
            Self::ExternalLegislatedTestEquipment(_) => "ExternalLegislatedTestEquipment",
            Self::ExternalVehicleManufacturerTestEquipment(_) => {
                "ExternalVehicleManufacturerTestEquipment"
            }
            Self::InternalDataCollection(_) => "InternalDataCollection",
            Self::ExternalDataCollection(_) => "ExternalDataCollection",
            Self::IsoSaeFunctional(_) => "IsoSaeFunctional",
            Self::VehicleManufacturerFunctional(_) => "VehicleManufacturerFunctional",
        };
        write!(f, "{name}({:#06X})", self.get())
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for LogicalAddress {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.get().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for LogicalAddress {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <u16 as serde::Deserialize>::deserialize(deserializer).map(Self::from_raw)
    }
}

#[cfg(feature = "bin-proto")]
impl<E: bin_proto::Endianness, Ctx> bin_proto::BitEncode<E, Ctx> for LogicalAddress {
    fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, (): ()) -> bin_proto::Result<()>
    where
        W: bin_proto::BitWrite + ?Sized,
    {
        <u16 as bin_proto::BitEncode<E, _>>::encode(&self.get(), write, ctx, ())
    }
}

#[cfg(feature = "bin-proto")]
impl<E: bin_proto::Endianness, Ctx> bin_proto::BitDecode<E, Ctx> for LogicalAddress {
    fn decode<R>(read: &mut R, ctx: &mut Ctx, (): ()) -> bin_proto::Result<Self>
    where
        R: bin_proto::BitRead + ?Sized,
    {
        <u16 as bin_proto::BitDecode<E, _>>::decode(read, ctx, ()).map(Self::from_raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use LogicalAddress as L;

    #[test]
    fn round_trip_all() {
        for value in u16::MIN..=u16::MAX {
            let addr = L::from(value);
            assert_eq!(value, addr.get());
            assert_eq!(value, u16::from(addr));
            assert_eq!(addr.is_functional(), (0xE000..=0xEFFF).contains(&value));
        }
    }

    #[test]
    fn boundaries() {
        let cases: &[(u16, L)] = &[
            (0x0000, L::IsoSaeReserved(0)),
            (0x0001, L::VehicleManufacturerSpecific(0x0001)),
            (0x0DFF, L::VehicleManufacturerSpecific(0x0DFF)),
            (0x0E00, L::ExternalLegislatedTestEquipment(0x0E00)),
            (0x0E7F, L::ExternalLegislatedTestEquipment(0x0E7F)),
            (0x0E80, L::ExternalVehicleManufacturerTestEquipment(0x0E80)),
            (0x0EFF, L::ExternalVehicleManufacturerTestEquipment(0x0EFF)),
            (0x0F00, L::InternalDataCollection(0x0F00)),
            (0x0F7F, L::InternalDataCollection(0x0F7F)),
            (0x0F80, L::ExternalDataCollection(0x0F80)),
            (0x0FFF, L::ExternalDataCollection(0x0FFF)),
            (0x1000, L::VehicleManufacturerSpecific(0x1000)),
            (0x7FFF, L::VehicleManufacturerSpecific(0x7FFF)),
            (0x8000, L::IsoSaeReserved(0x8000)),
            (0xDFFF, L::IsoSaeReserved(0xDFFF)),
            (0xE000, L::IsoSaeFunctional(0xE000)),
            (0xE3FF, L::IsoSaeFunctional(0xE3FF)),
            (0xE400, L::VehicleManufacturerFunctional(0xE400)),
            (0xEFFF, L::VehicleManufacturerFunctional(0xEFFF)),
            (0xF000, L::IsoSaeReserved(0xF000)),
            (0xFFFF, L::IsoSaeReserved(0xFFFF)),
        ];
        for &(value, expected) in cases {
            assert_eq!(expected, L::from_raw(value), "{value:#06X}");
        }
    }

    #[test]
    fn functional() {
        assert!(!L::from_raw(0xDFFF).is_functional());
        assert!(L::from_raw(0xE000).is_functional());
        assert!(L::from_raw(0xEFFF).is_functional());
        assert!(!L::from_raw(0xF000).is_functional());
        assert!(!L::from_raw(0x0E00).is_functional());
    }

    #[test]
    fn ordering() {
        assert!(L::from_raw(1) < L::from_raw(0xE000));
    }

    #[test]
    #[cfg(feature = "std")]
    fn debug() {
        assert_eq!(
            "ExternalLegislatedTestEquipment(0x0E00)",
            format!("{:?}", L::from_raw(0x0E00))
        );
    }
}
