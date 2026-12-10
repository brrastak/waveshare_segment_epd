/// Command set for the Waveshare 1.9inch segment e-Paper display.
/// Driver IC: IST7134
pub enum Command {

    PowerOn = 0x2B,
    PowerOff = 0x28,

    // Address = 0
    WriteRAMAddress = 0x40,

    // 0xA4 | 0x03
    SetBoostRatio = 0xA7,

    ExitSleepMode = 0xAC,
    EnterSleepMode = 0xAD,

    DisplayOff = 0xAE,
    DisplayOn = 0xAF,
    
    TempCompensationOff = 0xE0,
    TempCompensationOn = 0xE1,
    
    LatchData1Off = 0xA8,
    LatchData1On = 0xA9,
    LatchData2Off = 0xAA,
    LatchData2On = 0xAB,
    
    // This command is followed by a single byte for CT value
    SetCT = 0x81,
    
    // This command is followed by a single byte for frame time
    SetDefaultFrameTime = 0xE7,

    SetWaveform = 0x82,

    SetDefaultRegulationRatio = 0x7E,
}

pub const DEFAULT_CT_VALUE: u8 = 0xB4;

// 300ms - suitable for temperature > 20°C
pub const DEFAULT_FRAME_TIME: u8 = 0x0E;
