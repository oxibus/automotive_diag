enum_impls!(@tests doip, PayloadType, u16);
bin_proto_word_wrapper_test!(doip, PayloadType, PayloadTypeWord);
assert_display_hash!(PayloadType, @"6140498401521154007");
python_test!(doip, PayloadType, GenericNack, VehicleIdentificationRequest);

range_enum! {
    /// Any 16-bit `DoIP` payload type: either a [`PayloadType`] defined by ISO 13400-2, or a value
    /// of the reserved or manufacturer specific ranges.
    pub enum PayloadTypeWord(u16) {
        /// A payload type defined by ISO 13400-2
        Standard(PayloadType),
        /// Reserved for manufacturer specific use: `0xF000..=0xFFFF`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificPayloadType) = 0xF000..=0xFFFF,
        /// Reserved by ISO: any value below `0xF000` that is not a [`PayloadType`]
        else IsoSaeReserved(IsoSaeReservedPayloadType),
    }
}

compact_enum! {
    /// Defines the variants of payloads available to `DoIP`.
    ///
    /// `PayloadType` values map to the `u16` representing the bytes it makes up
    /// within the `DoIP` packet.
    pub struct PayloadType(u16) {
        /// Generic Negative Acknowledge
        GenericNack = 0x0000,

        /// Vehicle Identification Request
        VehicleIdentificationRequest = 0x0001,

        /// Vehicle Identification Request by EID
        VehicleIdentificationRequestEid = 0x0002,

        /// Vehicle Identification Request by VIN
        VehicleIdentificationRequestVin = 0x0003,

        /// Vehicle Announcement Message
        VehicleAnnouncementMessage = 0x0004,

        /// Routing Activation Request
        RoutingActivationRequest = 0x0005,

        /// Routing Activation Response
        RoutingActivationResponse = 0x0006,

        /// Alive Check Request
        AliveCheckRequest = 0x0007,

        /// Alive Check Response
        AliveCheckResponse = 0x0008,

        /// Entity Status Request
        EntityStatusRequest = 0x4001,

        /// Entity Status Response
        EntityStatusResponse = 0x4002,

        /// Power Information Request
        ///
        /// Also known as diagnostic power mode information request.
        PowerInformationRequest = 0x4003,

        /// Power Information Response
        ///
        /// Also known as diagnostic power mode information response.
        PowerInformationResponse = 0x4004,

        /// Diagnostic Message
        DiagnosticMessage = 0x8001,

        /// Diagnostic Message Acknowledgement
        DiagnosticMessageAck = 0x8002,

        /// Diagnostic Message Negative Acknowledgement
        DiagnosticMessageNack = 0x8003,

        /// Transport Protocol Status of a gatewayed request on a vehicle sub-network
        TransportProtocolStatus = 0x9001,
    }
}
