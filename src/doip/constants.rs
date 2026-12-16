//! Fixed values defined by ISO 13400-2 that are not part of an enumeration.

/// Default `DoIP` port: UDP discovery (vehicle identification, announcement, ...) and
/// unsecured TCP data, `13400` (ISO 13400-2:2019, Section 9.2, `TCP_DATA` / `UDP_DISCOVERY` /
/// `UDP_TEST_EQUIPMENT_REQUEST`).
pub const DOIP_PORT: u16 = 13400;

/// Default `DoIP` port for TLS secured TCP data, `3496` (ISO 13400-2:2019, Section 9.2,
/// `TLS_DATA`).
pub const DOIP_TLS_PORT: u16 = 3496;

/// Length in bytes of a VIN (ISO 3779), as carried in vehicle identification messages
/// (ISO 13400-2:2019, Table 1 / Table 5).
pub const DOIP_VIN_LEN: usize = 17;

/// Length in bytes of an `EID` (entity identification, usually a MAC address) in vehicle
/// identification messages (ISO 13400-2:2019, Table 5).
pub const DOIP_EID_LEN: usize = 6;

/// Length in bytes of a `GID` (group identification) in vehicle announcement messages
/// (ISO 13400-2:2019, Table 5).
pub const DOIP_GID_LEN: usize = 6;

/// Reserved value of the `DoIP` protocol version byte (ISO 13400-2:2019, Table 16). It is
/// intentionally not a `ProtocolVersion` variant, which only lists versions that
/// can be used: a header with this version is a malformed one.
pub const RESERVED_PROTOCOL_VERSION: u8 = 0x00;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doip::ProtocolVersion;

    #[test]
    fn values() {
        assert_eq!(DOIP_PORT, 13400);
        assert_eq!(DOIP_TLS_PORT, 3496);
        assert_eq!(DOIP_VIN_LEN, 17);
        assert_eq!(DOIP_EID_LEN, 6);
        assert_eq!(DOIP_GID_LEN, 6);
    }

    #[test]
    fn reserved_version_is_not_a_version() {
        assert_eq!(ProtocolVersion::from_repr(RESERVED_PROTOCOL_VERSION), None);
    }
}
