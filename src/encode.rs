// Turn numbers into corresponding set of activated segments
use crate::interface::Error;

pub fn encode_temperature(temp: i32) -> Result<[u8; 3], Error> {
    if temp < -99 || temp > 999 {
        return Err(Error::NumberOutOfRange);
    }

    let mut digits = [0u8; 3];
    let abs_temp = temp.abs() as u32;

    for i in 0..3 {
        let digit = (abs_temp / 10u32.pow(2 - i as u32)) % 10;
        digits[i] = encode_digit(digit as u8)?;
    }

    Ok(digits)
}

pub fn encode_humidity(humidity: u8) -> Result<[u8; 2], Error> {
    if humidity > 100 {
        return Err(Error::NumberOutOfRange);
    }

    let mut digits = [0u8; 2];

    for i in 0..2 {
        let digit = (humidity / 10u8.pow(1 - i as u32)) % 10;
        digits[i] = encode_digit(digit)?;
    }

    Ok(digits)
}

fn encode_digit(digit: u8) -> Result<u8, Error> {
    match digit {
        0 => Ok(0b00111111),
        1 => Ok(0b00000110),
        2 => Ok(0b01011011),
        3 => Ok(0b01001111),
        4 => Ok(0b01100110),
        5 => Ok(0b01101101),
        6 => Ok(0b01111101),
        7 => Ok(0b00000111),
        8 => Ok(0b01111111),
        9 => Ok(0b01101111),
        _ => Err(Error::NumberOutOfRange),
    }
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
