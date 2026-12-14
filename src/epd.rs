use embedded_hal;
use embedded_hal_async::delay::DelayNs;


pub struct Epd<BUSY, RST, I2C> {
    pub busy: BUSY,
    pub rst: RST,
    pub i2c: core::marker::PhantomData<I2C>,
}

pub enum Error<E> {
    NumberOutOfRange,
    IoError(E),
    I2cError(E),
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

impl<BUSY, RST, I2C> Epd<BUSY, RST, I2C> {
    #[cfg(not(feature = "async"))]
    pub fn new(busy: BUSY, rst: RST, i2c: I2C) -> Self {
        Epd { busy, rst, i2c: core::marker::PhantomData }
    }

    #[cfg(feature = "async")]
    pub async fn new(busy: BUSY, rst: RST) -> Self {
        Epd { busy, rst }
    }

    #[cfg(not(feature = "async"))]
    pub fn init(&mut self) {
        // Initialize the display
    }

    #[cfg(feature = "async")]
    pub async fn init(&mut self) {
        // Initialize the display
    }

    pub fn sleep(&mut self) {
        // Put the display to sleep
    }

    pub fn wakeup(&mut self) {
        // Wake the display from sleep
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
