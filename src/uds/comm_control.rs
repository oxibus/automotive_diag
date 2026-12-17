/// ECU Communication types
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "display", derive(displaydoc::Display))]
#[cfg_attr(feature = "display", ignore_extra_doc_attributes)]
pub enum CommunicationType {
    /// Application layer communication (inter-signal exchanges) between ECUs
    NormalCommunication,
    /// Network management related communication
    NetworkManagement,
    /// Both application layer communication and network management communication
    All,
}

range_type!(
    /// Custom subnet number
    CustomSubnet(u8): 0x01..=0x0E
);

/// ECU communication subnet type
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "display", derive(displaydoc::Display))]
#[cfg_attr(feature = "display", ignore_extra_doc_attributes)]
pub enum Subnet {
    /// All subnets
    All,
    /// Custom Subnet ID. Values range from 0x01-0x0E
    Custom(CustomSubnet),
    /// Only the network on which the request was received
    RxOnly,
}

/// Decode communication type and subnet from a single byte. If the low 4 bits are not a valid
/// communication type, the low 4 bits are returned as an error.
pub fn decode_communication_type(value: u8) -> Result<(CommunicationType, Subnet), u8> {
    let typ = match value & 0x0F {
        0x01 => CommunicationType::NormalCommunication,
        0x02 => CommunicationType::NetworkManagement,
        0x03 => CommunicationType::All,
        value => return Err(value),
    };

    let subnet = match value >> 4 {
        0x00 => Subnet::All,
        0x0F => Subnet::RxOnly,
        x => Subnet::Custom(CustomSubnet([x])),
    };

    Ok((typ, subnet))
}

/// Encode communication type and subnet into a single byte
#[must_use]
pub fn encode_communication_type(typ: CommunicationType, subnet: Subnet) -> u8 {
    let typ = match typ {
        CommunicationType::NormalCommunication => 0x01,
        CommunicationType::NetworkManagement => 0x02,
        CommunicationType::All => 0x03,
    };

    let subnet = match subnet {
        Subnet::All => 0x00,
        Subnet::Custom(x) => x.get(),
        Subnet::RxOnly => 0x0F,
    };

    typ | (subnet << 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_subnet_range() {
        assert!(CustomSubnet::new(0).is_none());
        assert!(CustomSubnet::new(0x0F).is_none());
        assert!(CustomSubnet::new(0x10).is_none());
        assert_eq!(CustomSubnet::new(0x01).unwrap().get(), 0x01);
        assert_eq!(CustomSubnet::new(0x0E).unwrap().get(), 0x0E);
    }

    #[test]
    fn encode_decode_enum() {
        for value in 0_u8..=0xFF {
            match decode_communication_type(value) {
                Ok((typ, sub)) => {
                    let enc = encode_communication_type(typ, sub);
                    assert_eq!(value, enc, "{value:#04X} → ({typ:?}, {sub:?}) → {enc:#04X}");
                }
                Err(err) => {
                    assert_eq!(value & 0x0F, err);
                }
            }
        }
    }
}
