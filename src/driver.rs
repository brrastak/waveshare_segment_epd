use crate::epd::Epd;
use crate::command::Command;

impl<BUSY, RST> Epd<BUSY, RST> {

    #[cfg(not(feature = "async"))]
    pub fn reset(&mut self) {
        // Reset the display
    }

    #[cfg(feature = "async")]
    pub async fn reset(&mut self) {
        // Reset the display
    }

    pub fn send_command(&mut self, command: Command) {
        // Send command to the display
    }

    pub fn send_command_with_data(&mut self, command: Command, data: &[u8]) {
        // Send command with data to the display
    }

    #[cfg(not(feature = "async"))]
    pub fn wait_until_not_busy(&mut self) {
        // Wait until the display is not busy
    }

    #[cfg(feature = "async")]
    pub async fn wait_until_not_busy(&mut self) {
        // Wait until the display is not busy
    }
}
