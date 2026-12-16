use embedded_hal;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal_async;
use embedded_hal::i2c::I2c;

use crate::command::*;

pub struct Epd<BUSY, RST, I2C> {
    pub busy: BUSY,
    pub rst: RST,
    pub i2c: core::marker::PhantomData<I2C>,
}

#[derive(Debug)]
pub enum Error<E1, E2, E3> {
    NumberOutOfRange,
    InputPinError(E1),
    OutputPinError(E2),
    I2cError(E3),
}

pub enum TempSymbol {
    None,
    Celsius,
    Fahrenheit,
}

pub enum PercentSymbol {
    Off,
    On,
}

pub enum BluetoothSymbol {
    Off,
    On,
}

pub enum BatterySymbol {
    None,
    Empty,
    Medium,
    Full,
}

pub enum DisplayLine {
    TempLine,
    HumidityLine,
}

impl<BUSY, RST, I2C> Epd<BUSY, RST, I2C>
where
    BUSY: InputPin,
    RST: OutputPin,
    I2C: I2c,
{

    #[cfg(not(feature = "async"))]
    pub fn new(busy: BUSY, rst: RST, i2c: &mut I2C, delay: &mut impl embedded_hal::delay::DelayNs) -> Result<Self, Error<BUSY::Error, RST::Error, I2C::Error>> {
        let mut epd = Epd { busy, rst, i2c: core::marker::PhantomData };
        epd.init(delay, i2c)?;
        Ok(epd)
    }

    #[cfg(feature = "async")]
    pub async fn new(busy: BUSY, rst: RST, i2c: I2C, delay: &mut impl embedded_hal::delay::DelayNs) -> Result<Self, Error<BUSY::Error, RST::Error, I2C::Error>> {
        let mut epd = Epd { busy, rst, i2c: core::marker::PhantomData };
        epd.init(delay).await?;
        Ok(epd)
    }

    #[cfg(not(feature = "async"))]
    pub fn init(&mut self, delay: &mut impl embedded_hal::delay::DelayNs, i2c: &mut I2C) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        self.reset(delay)?;

        self.send_command(i2c, Command::PowerOn)?;
        delay.delay_ms(10);
        
        self.send_command(i2c, Command::SetBoostRatio)?;
        self.send_command(i2c, Command::TempCompensationOff)?;
        delay.delay_ms(10);

        self.send_command(i2c, Command::SetDefaultRegulationRatio)?;
        self.send_command_with_data(i2c, Command::SetCT, &[DEFAULT_CT_VALUE])?;
        self.wait_until_not_busy()?;

        self.send_command_with_data(i2c, Command::SetDefaultFrameTime, &[DEFAULT_FRAME_TIME])?;

        Ok(())
    }

    #[cfg(feature = "async")]
    pub async fn init(&mut self, delay: &mut impl embedded_hal::delay::DelayNs) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        // Initialize the display
        Ok(())
    }

    pub fn sleep(&mut self, i2c: &mut I2C) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        self.send_command(i2c, Command::PowerOff)?;
        self.send_command(i2c, Command::EnterSleepMode)?;

        Ok(())
    }

    pub fn wakeup(&mut self, i2c: &mut I2C) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        self.send_command(i2c, Command::ExitSleepMode)?;
        self.send_command(i2c, Command::PowerOn)?;

        Ok(())
    }

    pub fn clear(&mut self) {
        // Clear the display
    }

    pub fn write_temp_line(&mut self, temp: i32, symbol: TempSymbol) {
        // Write temperature line to the display
    }

    pub fn write_humidity_line(&mut self, humidity: u8, symbol: PercentSymbol) {
        // Write humidity line to the display
    }

    pub fn set_bluetooth_symbol(&mut self, symbol: BluetoothSymbol) {
        // Set Bluetooth symbol on the display
    }

    pub fn set_battery_symbol(&mut self, symbol: BatterySymbol) {
        // Set battery symbol on the display
    }

    #[cfg(not(feature = "async"))]
    pub fn update(&mut self) {
        // Update the display with the drawn content
    }

    #[cfg(feature = "async")]
    pub async fn update(&mut self) {
        // Update the display with the drawn content
    }

    pub fn release(self) -> (BUSY, RST) {
        (self.busy, self.rst)
    }
}
