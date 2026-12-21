use ryn_parse::bytes;

use crate::{Error, Result, err};

fn past_the_end(offset: usize) -> Error {
    err(format!("read past the end of a table at {offset}"))
}

pub fn u16_at(data: &[u8], offset: usize) -> Result<u16> {
    bytes::be_u16(data, offset).ok_or_else(|| past_the_end(offset))
}

pub fn i16_at(data: &[u8], offset: usize) -> Result<i16> {
    u16_at(data, offset).map(|v| v as i16)
}

pub fn u32_at(data: &[u8], offset: usize) -> Result<u32> {
    bytes::be_u32(data, offset).ok_or_else(|| past_the_end(offset))
}

pub fn set_u16(data: &mut [u8], offset: usize, value: u16) -> Result<()> {
    data.get_mut(offset..offset + 2)
        .map(|b| b.copy_from_slice(&value.to_be_bytes()))
        .ok_or_else(|| err(format!("write past the end of a table at {offset}")))
}

pub fn set_i16(data: &mut [u8], offset: usize, value: i16) -> Result<()> {
    set_u16(data, offset, value as u16)
}

pub fn set_u32(data: &mut [u8], offset: usize, value: u32) -> Result<()> {
    data.get_mut(offset..offset + 4)
        .map(|b| b.copy_from_slice(&value.to_be_bytes()))
        .ok_or_else(|| err(format!("write past the end of a table at {offset}")))
}

/// Rounds half up, as the font tools round coordinates: 0.5 to 1, -0.5 to 0.
pub fn ot_round(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}

pub fn to_i16(v: i32, what: &str) -> Result<i16> {
    i16::try_from(v).map_err(|_| err(format!("{what} {v} does not fit in 16 bits")))
}
