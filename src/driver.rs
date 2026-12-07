use crate::epd::Epd;
use crate::command::Command;

impl Epd {

    pub async fn reset(&mut self) {
        // Reset the display
    }

    pub fn send_command(&mut self, command: Command) {
        // Send command to the display
    }

    pub fn send_command_with_data(&mut self, command: Command, data: &[u8]) {
        // Send command with data to the display
    }
}
