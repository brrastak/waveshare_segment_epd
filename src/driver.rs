use core::future::poll_fn;
use core::task::Poll;
use embedded_hal;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal_async;
use embedded_hal::i2c::{I2c, Error};

use crate::epd::Epd;
// use crate::epd::Error;
use crate::command::Command;


impl<BUSY, RST, I2C: I2c> Epd<BUSY, RST, I2C>
where
    BUSY: InputPin,
    RST: OutputPin,
{

    #[cfg(not(feature = "async"))]
    pub fn reset(&mut self, delay: &mut impl embedded_hal::delay::DelayNs) -> Result<(), RST::Error> {
        self.disable_reset()?;
        delay.delay_ms(200);

        self.enable_reset()?;
        delay.delay_ms(20);

        self.disable_reset()?;
        delay.delay_ms(200);

        Ok(())
    }

    #[cfg(feature = "async")]
    pub async fn reset(&mut self, delay: &mut impl embedded_hal_async::delay::DelayNs) -> Result<(), RST::Error> {
        self.disable_reset()?;
        delay.delay_ms(200).await;

        self.enable_reset()?;
        delay.delay_ms(20).await;

        self.disable_reset()?;
        delay.delay_ms(200).await;

        Ok(())
    }

    pub fn send_command(&mut self, i2c: &mut I2C, command: Command) -> Result<(), I2C::Error> {
        i2c.write(COMMAND_I2C_ADDRESS, &[command as u8])?;
        Ok(())
    }

    pub fn send_command_with_data(&mut self, i2c: &mut I2C, command: Command, data: &[u8]) -> Result<(), I2C::Error> {
        i2c.write(COMMAND_I2C_ADDRESS, &[command as u8])?;
        i2c.write(DATA_I2C_ADDRESS, data)?;
        Ok(())
    }
    
    #[cfg(not(feature = "async"))]
    pub fn wait_until_not_busy(&mut self) -> Result<(), BUSY::Error> {
        while self.is_busy()? {
        }
        Ok(())
    }

    #[cfg(feature = "async")]
    pub async fn wait_until_not_busy(&mut self) -> Result<(), BUSY::Error> {
        poll_fn(|_| match self.is_busy() {
            Ok(true) => Poll::Pending,
            Ok(false) => Poll::Ready(Ok(())),
            Err(e) => Poll::Ready(Err(e)),
        })
        .await
    }

    /// Busy pin high means the display is busy
    fn is_busy(&mut self) -> Result<bool, BUSY::Error> {
        self.busy.is_high()
    }

    fn enable_reset(&mut self) -> Result<(), RST::Error> {
        self.rst.set_low()
    }

    fn disable_reset(&mut self) -> Result<(), RST::Error> {
        self.rst.set_high()
    }
}

const COMMAND_I2C_ADDRESS: u8 = 0x3C;
const DATA_I2C_ADDRESS: u8 = 0x3D;
