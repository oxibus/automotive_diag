enum_wrapper!(obd2, DataPid, DataPidByte);
python_test!(obd2, DataPid, PidSupport0120, PidSupport6180);

/// OBD2 data PIDs used for Service 01 and 02
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum DataPid {
    PidSupport0120 = 0x00,
    StatusSinceDtcCleared = 0x01,
    FreezeDtc = 0x02,
    FuelSystemStatus = 0x03,
    CalculatedEngineLoad = 0x04,
    EngineCoolantTemp = 0x05,
    ShortTermFuelTrimBank1 = 0x06,
    LongTermFuelTrimBank1 = 0x07,
    ShortTermFuelTrimBank2 = 0x08,
    LongTermFuelTrimBank2 = 0x09,
    FuelPressureGauge = 0x0A,
    IntakeManifoldAbsPressure = 0x0B,
    EngineSpeed = 0x0C,
    VehicleSpeed = 0x0D,
    TimingAdvance = 0x0E,
    IntakeAirTemperature = 0x0F,
    MassAirFlow = 0x10,
    ThrottlePosition = 0x11,
    CommandedSecondaryAirStatus = 0x12,
    O2SensorsPresent2Banks = 0x13,
    OxygenSensor1 = 0x14,
    OxygenSensor2 = 0x15,
    OxygenSensor3 = 0x16,
    OxygenSensor4 = 0x17,
    OxygenSensor5 = 0x18,
    OxygenSensor6 = 0x19,
    OxygenSensor7 = 0x1A,
    OxygenSensor8 = 0x1B,
    ObdStandard = 0x1C,
    O2SensorsPresent4Banks = 0x1D,
    AuxInputStatus = 0x1E,
    RuntimeSinceStart = 0x1F,
    PidSupport2140 = 0x20,
    DistanceTraveledWithMilOn = 0x21,
    FuelRailPressure = 0x22,
    FuelRailGaugePressure = 0x23,
    OxygenSensor1LambdaVoltage = 0x24,
    OxygenSensor2LambdaVoltage = 0x25,
    OxygenSensor3LambdaVoltage = 0x26,
    OxygenSensor4LambdaVoltage = 0x27,
    OxygenSensor5LambdaVoltage = 0x28,
    OxygenSensor6LambdaVoltage = 0x29,
    OxygenSensor7LambdaVoltage = 0x2A,
    OxygenSensor8LambdaVoltage = 0x2B,
    CommandedEgr = 0x2C,
    EgrError = 0x2D,
    CommandedEvapPurge = 0x2E,
    FuelTankLevelInput = 0x2F,
    WarmupsSinceCodesCleared = 0x30,
    DistanceTraveledSinceCodesCleared = 0x31,
    EvapSystemVaporPressure = 0x32,
    AbsBarometricPressure = 0x33,
    OxygenSensor1LambdaCurrent = 0x34,
    OxygenSensor2LambdaCurrent = 0x35,
    OxygenSensor3LambdaCurrent = 0x36,
    OxygenSensor4LambdaCurrent = 0x37,
    OxygenSensor5LambdaCurrent = 0x38,
    OxygenSensor6LambdaCurrent = 0x39,
    OxygenSensor7LambdaCurrent = 0x3A,
    OxygenSensor8LambdaCurrent = 0x3B,
    CatTempBank1Sensor1 = 0x3C,
    CatTempBank2Sensor1 = 0x3D,
    CatTempBank1Sensor2 = 0x3E,
    CatTempBank2Sensor2 = 0x3F,
    PidSupport4160 = 0x40,
    MonitorStatusDriveCycle = 0x41,
    ControlModuleVoltage = 0x42,
    AbsLoadValue = 0x43,
    CommandedLambda = 0x44,
    RelativeThrottlePosition = 0x45,
    AmbientAirTemp = 0x46,
    AbsoluteThrottlePositionB = 0x47,
    AbsoluteThrottlePositionC = 0x48,
    AbsoluteThrottlePositionD = 0x49,
    AbsoluteThrottlePositionE = 0x4A,
    AbsoluteThrottlePositionF = 0x4B,
    CommandedThrottleActuator = 0x4C,
    TimeRunSinceMilOn = 0x4D,
    TimeSinceCodesCleared = 0x4E,
    MaximumLambdaVoltageCurrentPressure = 0x4F,
    MaximumAirFlowRate = 0x50,
    FuelType = 0x51,
    EthanolFuelPercentage = 0x52,
    AbsoluteEvapSystemVaporPressure = 0x53,
    EvapSystemVaporPressure2 = 0x54,
    ShortTermSecondaryOxygenSensorTrimBank1and3 = 0x55,
    LongTermSecondaryOxygenSensorTrimBank1and3 = 0x56,
    ShortTermSecondaryOxygenSensorTrimBank2and4 = 0x57,
    LongTermSecondaryOxygenSensorTrimBank2and4 = 0x58,
    FuelRailAbsPressure = 0x59,
    RelativePedalPosition = 0x5A,
    HybridBatteryPackLife = 0x5B,
    EngineOilTemp = 0x5C,
    FuelInjectionTiming = 0x5D,
    EngineFuelRate = 0x5E,
    EmissionsStandard = 0x5F,
    PidSupport6180 = 0x60,
    DriverDemandTorquePercent = 0x61,
    EngineTorquePercent = 0x62,
    /// Engine reference torque
    ReferenceTorque = 0x63,
    /// Engine percent torque at idle and at points 1-4 of the engine map
    EngineTorqueData = 0x64,
    AuxInputOutputSupport = 0x65,
    MassAirFlowSensor = 0x66,
    EngineCoolantTempSensors = 0x67,
    IntakeAirTempSensors = 0x68,
    /// Commanded, actual and error of EGR A and B
    EgrControlAB = 0x69,
    DieselIntakeAirFlowControl = 0x6A,
    EgrTemperature = 0x6B,
    ThrottleActuatorControlAB = 0x6C,
    FuelPressureControl = 0x6D,
    InjectionPressureControl = 0x6E,
    BoostPressureControl = 0x70,
    /// Variable geometry turbo control
    VgtControl = 0x71,
    WastegateControl = 0x72,
    ExhaustPressure = 0x73,
    TurbochargerRpm = 0x74,
    TurbochargerATemp = 0x75,
    TurbochargerBTemp = 0x76,
    ChargeAirCoolerTemp = 0x77,
    ExhaustGasTempBank1 = 0x78,
    ExhaustGasTempBank2 = 0x79,
    /// Particulate filter delta, inlet and outlet pressure
    ParticulateFilterBank1Pressure = 0x7A,
    /// Particulate filter delta, inlet and outlet pressure
    ParticulateFilterBank2Pressure = 0x7B,
    ParticulateFilterTemp = 0x7C,
    /// Particulate matter not-to-exceed (NTE) control area status
    ParticulateMatterNteStatus = 0x7E,
    /// Total, idle and power take-off engine run time
    EngineRunTime = 0x7F,
    PidSupport81A0 = 0x80,
    /// Run time with emission-increasing auxiliary emission control devices (AECD) 1-5 active
    AecdRunTime1To5 = 0x81,
    AecdRunTime6To10 = 0x82,
    /// `NOx` sensors 1 and 2 of banks 1 and 2
    NoxSensorsS1S2 = 0x83,
    ManifoldSurfaceTemp = 0x84,
    /// `NOx` reagent (e.g. urea) system
    NoxReagentSystem = 0x85,
    ParticulateMatterSensor = 0x86,
    ScrInducementSystem = 0x88,
    AecdRunTime11To15 = 0x89,
    AecdRunTime16To20 = 0x8A,
    DieselAftertreatment = 0x8B,
    /// Wide-range lambda of oxygen sensors 1 and 2 of banks 1 and 2
    OxygenSensorWideLambdaS1S2 = 0x8C,
    AbsoluteThrottlePositionG = 0x8D,
    EngineFrictionTorque = 0x8E,
    ParticulateMatterSensorBanks = 0x8F,
    /// World-wide harmonized OBD (WWH-OBD) vehicle information
    WwhVehicleInfo = 0x90,
    WwhEcuInfo = 0x91,
    FuelSystemControl = 0x92,
    WwhMilCounters = 0x93,
    NoxWarningInducementCounters = 0x94,
    /// Hybrid/EV system data
    HybridEvSystemData = 0x9A,
    /// Diesel exhaust fluid (DEF) sensor
    DefSensor = 0x9B,
    /// Wide-range lambda of oxygen sensors 3 and 4 of banks 1 and 2
    OxygenSensorWideLambdaS3S4 = 0x9C,
    EngineFuelRateAlternate = 0x9D,
    ExhaustFlowRate = 0x9E,
    FuelSystemPercentageUse = 0x9F,
    PidSupportA1C0 = 0xA0,
    /// Corrected `NOx` sensors 1 and 2 of banks 1 and 2
    NoxSensorsCorrectedS1S2 = 0xA1,
    CylinderFuelRate = 0xA2,
    TransmissionActualGear = 0xA4,
    DefDosing = 0xA5,
    Odometer = 0xA6,
    /// `NOx` sensors 3 and 4 of banks 1 and 2
    NoxSensorsS3S4 = 0xA7,
    /// Corrected `NOx` sensors 3 and 4 of banks 1 and 2
    NoxSensorsCorrectedS3S4 = 0xA8,
    PidSupportC1E0 = 0xC0,
    FuelLevelInputAB = 0xC3,
    ParticulateControlDiagnostic = 0xC4,
    LowPressureFuelPressureAB = 0xC5,
    /// Particulate control and reagent injection monitoring counters
    EmissionMonitoringCounters = 0xC6,
    DistanceSinceReflash = 0xC7,
    /// Particulate (PCD) and `NOx` (NCD) control warning lamps
    EmissionWarningLamps = 0xC8,
}

#[cfg(all(test, feature = "std", feature = "iter"))]
mod tests {
    use super::*;

    #[test]
    fn test_all_pids() {
        use strum::IntoEnumIterator as _;

        let all = DataPid::iter()
            .map(|p| format!("{:#04X} {p:?}", p.to_repr()))
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!(all);
    }
}
