#![doc = include_str!("../docs/lib.rs.md")]

mod bcd2bin;
mod bin2bcd;

/// 34-digits BCD.
pub const BCD_DIGITS_34: usize = 34;

/// 3-digits BCD.
pub const BCD_DIGITS_3: usize = 3;

/// 128-bit binary.
const BIN_BITS_128: usize = 128;

/// 8-bit binary.
const BIN_BITS_8: usize = 8;

pub use crate::bcd2bin::{bcd2bin8, bcd2bin128};
pub use crate::bin2bcd::{bin2bcd8, bin2bcd128};
