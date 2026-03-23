use crate::lex::{Lex, LexErrorKind, LexResult, expect, span, take_while};
use crate::strict_partial_ord::StrictPartialOrd;
use serde::Serialize;
use std::ops::RangeInclusive;

fn lex_digits(input: &str) -> LexResult<'_, &str> {
    // Lex any supported digits (up to radix 16) for better error locations.
    take_while(input, "digit", |c| c.is_ascii_hexdigit())
}

fn parse_number<'i>((input, rest): (&'i str, &'i str), radix: u32) -> LexResult<'i, u64> {
    match u64::from_str_radix(input, radix) {
        Ok(res) => Ok((res, rest)),
        Err(err) => Err((LexErrorKind::ParseInt { err, radix }, input)),
    }
}

impl Lex<'_> for u64 {
    fn lex(input: &str) -> LexResult<'_, Self> {
        if let Ok(input) = expect(input, "0x") {
            parse_number(lex_digits(input)?, 16)
        } else if input.starts_with('0') {
            // not using `expect` because we want to include `0` too
            parse_number(lex_digits(input)?, 8)
        } else {
            // don't care for negative numbers like int.rs does, we're unsigned
            parse_number(lex_digits(input)?, 10)
        }
    }
}

/// A range of unsigned 64-bit integers defined by start and end.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct UInt64Range(RangeInclusive<u64>);

impl From<u64> for UInt64Range {
    fn from(i: u64) -> Self {
        UInt64Range(i..=i)
    }
}

impl From<RangeInclusive<u64>> for UInt64Range {
    fn from(r: RangeInclusive<u64>) -> Self {
        UInt64Range(r)
    }
}

impl Lex<'_> for UInt64Range {
    fn lex(input: &str) -> LexResult<'_, Self> {
        let initial_input = input;
        let (first, input) = u64::lex(input)?;
        let (last, input) = if let Ok(input) = expect(input, "..") {
            u64::lex(input)?
        } else {
            (first, input)
        };
        if last < first {
            return Err((
                LexErrorKind::IncompatibleRangeBounds,
                span(initial_input, input),
            ));
        }
        Ok(((first..=last).into(), input))
    }
}

impl From<UInt64Range> for RangeInclusive<u64> {
    fn from(range: UInt64Range) -> Self {
        range.0
    }
}

impl<'a> From<&'a UInt64Range> for RangeInclusive<u64> {
    fn from(range: &'a UInt64Range) -> Self {
        RangeInclusive::new(*range.0.start(), *range.0.end())
    }
}

impl StrictPartialOrd for u64 {}

#[test]
fn test() {
    use std::str::FromStr;

    assert_ok!(u64::lex("0"), 0u64, "");
    assert_ok!(u64::lex("0-"), 0u64, "-");
    assert_ok!(u64::lex("0x1f5+"), 501u64, "+");
    assert_ok!(u64::lex("0123;"), 83u64, ";");
    assert_ok!(u64::lex("78!"), 78u64, "!");
    assert_ok!(u64::lex("0xefg"), 239u64, "g");
    assert_err!(
        u64::lex("-12-"),
        LexErrorKind::ExpectedName("digit"),
        "-12-"
    );
    assert_err!(
        u64::lex("-2147483649!"),
        LexErrorKind::ExpectedName("digit"),
        "-2147483649!"
    );
    assert_ok!(u64::lex("2147483648!"), 2147483648u64, "!");
    assert_err!(
        u64::lex("18446744073709551616!"),
        LexErrorKind::ParseInt {
            err: u64::from_str("18446744073709551616").unwrap_err(),
            radix: 10
        },
        "18446744073709551616"
    );
    assert_err!(
        u64::lex("10fex"),
        LexErrorKind::ParseInt {
            err: u64::from_str("10fe").unwrap_err(),
            radix: 10
        },
        "10fe"
    );
    assert_ok!(UInt64Range::lex("78!"), 78u64.into(), "!");
    assert_ok!(UInt64Range::lex("0..10"), (0u64..=10u64).into());
    assert_ok!(UInt64Range::lex("0123..0xefg"), (83u64..=239u64).into(), "g");
    assert_err!(
        UInt64Range::lex("-20..-10"),
        LexErrorKind::ExpectedName("digit"),
        "-20..-10"
    );
    assert_err!(
        UInt64Range::lex("10..0"),
        LexErrorKind::IncompatibleRangeBounds,
        "10..0"
    );
}
