// Waveforms for the Waveshare 1.9inch segment e-Paper display
// Original comments you can see below, they're not really clear
//
// 1.
// DU waveform white extinction diagram + black out diagram
// Bureau of brush waveform
//
// 2.
// GC waveform
// The brush waveform
//
// 3.
// 5 waveform  better ghosting
// Boot waveform
//
// My interpretation:
// 1. Default and fast
// 2. For periodical full-screen refresh
// 3. Better quality, for initial screen refresh
//
// Last byte of each waveform is, in fact, the frame number set command, 0x60 | 0bXXXX

pub const LUT_DU_WB: [u8; 6] = [0x80, 0x00, 0xC0, 0x80, 0x80, 0x62];
pub const LUT_GC: [u8; 6] = [0x20, 0x00, 0xA0, 0x80, 0x40, 0x63];
pub const LUT_5S: [u8; 6] = [0x28, 0x20, 0xA8, 0xA0, 0x50, 0x65];
