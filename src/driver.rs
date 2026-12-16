use core::future::poll_fn;
use core::task::Poll;
use embedded_hal;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal_async;
use embedded_hal::i2c::I2c;

use crate::interface::Epd;
use crate::interface::Error;
use crate::command::*;


impl<BUSY, RST, I2C> Epd<BUSY, RST, I2C>
where
    BUSY: InputPin,
    RST: OutputPin,
    I2C: I2c,
{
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

    #[cfg(not(feature = "async"))]
    pub fn reset(&mut self, delay: &mut impl embedded_hal::delay::DelayNs) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        self.disable_reset()?;
        delay.delay_ms(200);

        self.enable_reset()?;
        delay.delay_ms(20);

        self.disable_reset()?;
        delay.delay_ms(200);

        Ok(())
    }

    #[cfg(feature = "async")]
    pub async fn reset(&mut self, delay: &mut impl embedded_hal_async::delay::DelayNs) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        self.disable_reset()?;
        delay.delay_ms(200).await;

        self.enable_reset()?;
        delay.delay_ms(20).await;

        self.disable_reset()?;
        delay.delay_ms(200).await;

        Ok(())
    }

    pub fn send_command(&mut self, i2c: &mut I2C, command: Command) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        i2c.write(COMMAND_I2C_ADDRESS, &[command as u8]).map_err(Error::I2cError)?;
        Ok(())
    }

    pub fn send_command_with_data(&mut self, i2c: &mut I2C, command: Command, data: &[u8]) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        i2c.write(COMMAND_I2C_ADDRESS, &[command as u8]).map_err(Error::I2cError)?;
        i2c.write(COMMAND_I2C_ADDRESS, data).map_err(Error::I2cError)?;
        Ok(())
    }

    pub fn send_data(&mut self, i2c: &mut I2C, data: &[u8]) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        i2c.write(DATA_I2C_ADDRESS, data).map_err(Error::I2cError)?;
        Ok(())
    }
    
    #[cfg(not(feature = "async"))]
    pub fn wait_until_not_busy(&mut self) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        while self.is_busy()? {
        }
        Ok(())
    }

    #[cfg(feature = "async")]
    pub async fn wait_until_not_busy(&mut self) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        poll_fn(|_| match self.is_busy() {
            Ok(true) => Poll::Pending,
            Ok(false) => Poll::Ready(Ok(())),
            Err(e) => Poll::Ready(Err(e)),
        })
        .await
    }

    /// Busy pin high means the display is busy
    fn is_busy(&mut self) -> Result<bool, Error<BUSY::Error, RST::Error, I2C::Error>> {
        self.busy.is_high().map_err(Error::InputPinError)
    }

    fn enable_reset(&mut self) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        self.rst.set_low().map_err(Error::OutputPinError)
    }

    fn disable_reset(&mut self) -> Result<(), Error<BUSY::Error, RST::Error, I2C::Error>> {
        self.rst.set_high().map_err(Error::OutputPinError)
    }
}

const COMMAND_I2C_ADDRESS: u8 = 0x3C;
const DATA_I2C_ADDRESS: u8 = 0x3D;
