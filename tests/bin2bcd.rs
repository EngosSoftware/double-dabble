use bin2bcd::{BCD_DIGITS_3, BCD_DIGITS_34, bin2bcd8, bin2bcd128};

#[test]
fn test_bcd8_1_digit() {
    let mut bcd = [0; BCD_DIGITS_3];
    bin2bcd8(1, &mut bcd);
    assert_eq!("[0, 0, 1]", format!("{bcd:?}"));
}

#[test]
fn test_bcd8_2_digits() {
    let mut bcd = [0; BCD_DIGITS_3];
    bin2bcd8(89, &mut bcd);
    assert_eq!("[0, 8, 9]", format!("{bcd:?}"));
}

#[test]
fn test_bcd8_3_digits() {
    let mut bcd = [0; BCD_DIGITS_3];
    bin2bcd8(255, &mut bcd);
    assert_eq!("[2, 5, 5]", format!("{bcd:?}"));
}

#[test]
fn test_bcd128_1_digit() {
    let mut bcd = [0; BCD_DIGITS_34];
    bin2bcd128(1, &mut bcd);
    assert_eq!(
        "[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]",
        format!("{bcd:?}")
    );
}

#[test]
fn test_bcd128_8_digits() {
    let mut bcd = [0; BCD_DIGITS_34];
    bin2bcd128(89_999_999, &mut bcd);
    assert_eq!(
        "[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 9, 9, 9, 9, 9, 9, 9]",
        format!("{bcd:?}")
    );
}

#[test]
fn test_bcd128_16_digits() {
    let mut bcd = [0; BCD_DIGITS_34];
    bin2bcd128(8_999_999_999_999_999, &mut bcd);
    assert_eq!(
        "[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9]",
        format!("{bcd:?}")
    );
}

#[test]
fn test_bcd128_32_digits() {
    let mut bcd = [0; BCD_DIGITS_34];
    bin2bcd128(89_999_999_999_999_999_999_999_999_999_999, &mut bcd);
    assert_eq!(
        "[0, 0, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9]",
        format!("{bcd:?}")
    );
}

#[test]
fn test_bcd128_34_digits() {
    let mut bcd = [0; BCD_DIGITS_34];
    bin2bcd128(8_999_999_999_999_999_999_999_999_999_999_999, &mut bcd);
    assert_eq!(
        "[8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9]",
        format!("{bcd:?}")
    );
}
