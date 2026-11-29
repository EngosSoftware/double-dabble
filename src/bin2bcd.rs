use crate::{BCD_DIGITS_3, BCD_DIGITS_34, BIN_BITS_8, BIN_BITS_128};

/// Binary to BCD conversion macro.
#[macro_export]
macro_rules! bin2bcd {
    ($bits:expr, $digits:expr, $size:ty, $bin:tt, $bcd:tt) => {
        let mask: $size = 1 << ($bits - 1);
        let mut bit_mask;
        let mut carry = [0; $digits];
        let mut num = $bin;
        let mut flag = false;
        for _ in 0..$bits {
            bit_mask = if (num & mask) > 0 {
                flag = true;
                0x1
            } else {
                0x0
            };
            if flag {
                let mut k = $digits - 1;
                if $bcd[k] > 4 {
                    $bcd[k] += 3;
                }
                carry[k] = ($bcd[k] >> 3) & 0xF;
                $bcd[k] = (($bcd[k] << 1) & 0xF) | bit_mask;
                while k > 0 {
                    k -= 1;
                    if $bcd[k] > 4 {
                        $bcd[k] += 3;
                    }
                    carry[k] = ($bcd[k] >> 3) & 0xF;
                    $bcd[k] = (($bcd[k] << 1) | carry[k + 1]) & 0xF;
                }
            }
            num <<= 1;
        }
    };
}

/// Converts binary value to 3-digits BCD,
pub fn bin2bcd8(bin: u8, bcd: &mut [u8; BCD_DIGITS_3]) {
    bin2bcd!(BIN_BITS_8, BCD_DIGITS_3, u8, bin, bcd);
}

/// Converts binary value to 34-digits BCD.
pub fn bin2bcd128(bin: u128, bcd: &mut [u8; BCD_DIGITS_34]) {
    bin2bcd!(BIN_BITS_128, BCD_DIGITS_34, u128, bin, bcd);
}
