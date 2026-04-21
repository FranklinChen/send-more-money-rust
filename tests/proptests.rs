use proptest::prelude::*;
use send_more_money::types::Digit;
use send_more_money::utils::to_money_value;

proptest! {
    #[test]
    fn test_to_money_value_single_digit(d in 0u8..10u8) {
        prop_assert_eq!(to_money_value(&[Digit(d)]).0, d as usize);
    }

    #[test]
    fn test_to_money_value_two_digits(d1 in 0u8..10u8, d2 in 0u8..10u8) {
        prop_assert_eq!(to_money_value(&[Digit(d1), Digit(d2)]).0, (d1 as usize) * 10 + (d2 as usize));
    }

    #[test]
    fn test_to_money_value_equivalence(digits_raw in prop::collection::vec(0u8..10u8, 1..10)) {
        let digits: Vec<Digit> = digits_raw.iter().copied().map(Digit).collect();
        let n = to_money_value(&digits);
        let mut expected = 0;
        for &d in &digits_raw {
            expected = expected * 10 + (d as usize);
        }
        prop_assert_eq!(n.0, expected);
    }
}
