use std::{fmt::Debug, str::FromStr};

pub fn all_numbers<T>(text: &str) -> impl Iterator<Item = T>
where
    T: FromStr,
    T::Err: Debug,
{
    let bytes = text.as_bytes();
    let mut index = 0;

    std::iter::from_fn(move || {
        while index < bytes.len() && !starts_number(bytes, index) {
            index += 1;
        }
        if index == bytes.len() {
            return None;
        }

        let start = index;
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }

        let number = &text[start..index];
        Some(
            number.parse().unwrap_or_else(|error| {
                panic!("{number:?} doesn't fit the number type: {error:?}")
            }),
        )
    })
}

pub fn numbers<T, const N: usize>(text: &str) -> [T; N]
where
    T: FromStr,
    T::Err: Debug,
{
    let mut numbers = all_numbers(text);
    let array = std::array::from_fn(|_| {
        numbers
            .next()
            .unwrap_or_else(|| panic!("{text:?} holds fewer than {N} numbers"))
    });
    assert!(
        numbers.next().is_none(),
        "{text:?} holds more than {N} numbers"
    );
    array
}

fn starts_number(bytes: &[u8], index: usize) -> bool {
    match bytes[index] {
        b'0'..=b'9' => true,
        b'-' => {
            bytes.get(index + 1).is_some_and(u8::is_ascii_digit)
                && (index == 0 || !bytes[index - 1].is_ascii_alphanumeric())
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_numbers_between_any_text() {
        let found: Vec<i64> = all_numbers("p=0,4 v=3,-3").collect();

        assert_eq!(found, [0, 4, 3, -3]);
    }

    #[test]
    fn reads_a_dash_between_numbers_as_a_range() {
        let found: Vec<u64> = all_numbers("10-20,30-40").collect();

        assert_eq!(found, [10, 20, 30, 40]);
    }

    #[test]
    fn reads_a_dash_after_a_word_as_a_hyphen() {
        let found: Vec<i64> = all_numbers("day-12 x -4").collect();

        assert_eq!(found, [12, -4]);
    }

    #[test]
    fn fills_an_array() {
        let [x, y, z] = numbers::<i32, 3>("Position: <-1, 0, 42>");

        assert_eq!([x, y, z], [-1, 0, 42]);
    }

    #[test]
    #[should_panic(expected = "holds fewer than 3 numbers")]
    fn rejects_too_few() {
        numbers::<i32, 3>("1, 2");
    }

    #[test]
    #[should_panic(expected = "holds more than 1 numbers")]
    fn rejects_too_many() {
        numbers::<i32, 1>("1, 2");
    }
}
