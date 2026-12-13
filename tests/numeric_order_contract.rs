fn assert_order_and_multiplicity<T, Bits, const N: usize>(
    expected: [T; N],
    compare: impl FnMut(&T, &T) -> std::cmp::Ordering,
    bits: impl Fn(T) -> Bits,
) where
    T: Copy,
    Bits: Ord + std::fmt::Debug,
{
    let mut input = expected;
    input.reverse();
    let mut original_bits = input.map(&bits);

    input.sort_unstable_by(compare);
    let mut output_bits = input.map(&bits);
    assert_eq!(output_bits, expected.map(bits));

    original_bits.sort_unstable();
    output_bits.sort_unstable();
    assert_eq!(output_bits, original_bits);
}

#[test]
fn integer_order_includes_extrema_and_duplicates() {
    assert_order_and_multiplicity([0, 1, 1, u32::MAX], u32::cmp, |value| value);
    assert_order_and_multiplicity([0, 1, 1, u64::MAX], u64::cmp, |value| value);
    assert_order_and_multiplicity([i32::MIN, -1, 0, 0, i32::MAX], i32::cmp, |value| value);
    assert_order_and_multiplicity([i64::MIN, -1, 0, 0, i64::MAX], i64::cmp, |value| value);
}

#[test]
fn f32_total_order_preserves_special_encodings() {
    let ordered_bits = [
        0xffc0_0002,
        0xffc0_0001,
        0xff80_0001,
        0xff80_0000,
        0xff7f_ffff,
        0x8000_0001,
        0x8000_0000,
        0x0000_0000,
        0x0000_0001,
        0x7f7f_ffff,
        0x7f80_0000,
        0x7f80_0001,
        0x7fc0_0001,
        0x7fc0_0002,
        0x7fc0_0002,
    ];
    assert_order_and_multiplicity(
        ordered_bits.map(f32::from_bits),
        f32::total_cmp,
        f32::to_bits,
    );
}

#[test]
fn f64_total_order_preserves_special_encodings() {
    let ordered_bits = [
        0xfff8_0000_0000_0002,
        0xfff8_0000_0000_0001,
        0xfff0_0000_0000_0001,
        0xfff0_0000_0000_0000,
        0xffef_ffff_ffff_ffff,
        0x8000_0000_0000_0001,
        0x8000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0001,
        0x7fef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0x7ff0_0000_0000_0001,
        0x7ff8_0000_0000_0001,
        0x7ff8_0000_0000_0002,
        0x7ff8_0000_0000_0002,
    ];
    assert_order_and_multiplicity(
        ordered_bits.map(f64::from_bits),
        f64::total_cmp,
        f64::to_bits,
    );
}
