//! Lobby — Joltage Calculations
//!
//! There are Elevators which are currently inoperative and nearby batteries
//! need to be turned on to get them functioning again. The puzzle input contains
//! one bank of batteries per line, represented as a string of digit characters
//! (e.g. `987654321111111`). Each digit represents a battery that can be turned on
//! or off, turning on a battery contributes its digit to a total "joltage".
//! The joltage produced by a bank is the number formed by the digits of the
//! batteries that have been turned on in their original order.
//!
//! # Part One
//! Turn on exactly two batteries in every bank to produce the largest possible
//! joltage, then sum the resulting joltage from every bank.
//!
//! # Part Two
//! Turn on exactly twelve batteries in every bank to produce the largest possible
//! joltage, then sum the resulting joltage from every bank.
use crate::days::utils;
use std::io::BufRead;
use std::path::PathBuf;

/// Extracts all ASCII decimal digits from `input`, preserving their order
/// and skipping any non-digit characters.
///
/// Returns a vector containing each extracted digit as an `i64`.
fn extract_digits(input: &str) -> Vec<i64> {
    input
        .bytes()
        .filter_map(|b| b.checked_sub(b'0'))
        .filter(|&d| d < 10)
        .map(|d| d as i64)
        .collect()
}

/// Reads the file at `path` line by line, applies `func` to each line and
/// returns the sum of the results.
///
/// Panics if the file cannot be opened. Lines that fail to read are skipped.
fn sum_lines(path: &PathBuf, func: impl Fn(&str) -> i64) -> i64 {
    let reader = match utils::buffered_reader(path) {
        Ok(reader) => reader,
        Err(e) => {
            panic!("failed to open {}: {e}", path.display())
        }
    };
    let mut total_sum: i64 = 0;

    for line in reader.lines() {
        let line = match line {
            Ok(line) => line,
            Err(e) => {
                eprintln!("Warning: skipping a line, read error: {e}");
                continue;
            }
        };

        total_sum += func(&line);
    }

    total_sum
}

/// Returns the largest number that can be formed by selecting two digits from
/// `digits` without changing their order.
///
/// Returns `0` for an empty slice and the single digit itself for a
/// one element slice.
fn max_two_digit_value(digits: &[i64]) -> i64 {
    if digits.len() < 2 {
        if digits.is_empty() {
            return 0;
        }

        return digits[0];
    }

    let mut left = digits[0];
    let mut right = digits[1];

    for (&current, &next) in digits
        .iter()
        .zip(digits.iter().skip(1))
        .skip(1)
    {
        if current > left {
            left = current;
            right = next;
        } else if next > right {
            right = next;
        }
    }

    left * 10 + right
}

/// Part 1 — sums the largest joltage each bank can produce when exactly two
/// batteries are turned on.
///
/// See [`max_two_digit_value`] for the selection logic of the joltage.
pub fn total_two_digit_joltage(path: &PathBuf) -> i64 {
    sum_lines(path, |line| max_two_digit_value(&extract_digits(line)))
}

/// Returns the largest number that can be formed by selecting twelve digits from
/// `digits` without changing their order.
///
/// Returns `0` for a slice smaller than 12 digits.
fn max_twelve_digit_value(digits: &[i64]) -> i64 {
    if digits.len() < 12 {
        return 0;
    }

    let mut candidate = vec![0; 12];
    let mut pos = 0;
    let mut number_len = digits.len();
    let mut pattern_len = 12;
    let mut candidate_range_len = number_len - pattern_len;
    let mut i = 0;

    while i < digits.len() {
        let mut number_found_index = 0;

        for j in 0..=candidate_range_len {
            if candidate[pos] < digits[i + j] {
                candidate[pos] = digits[i + j];
                number_found_index = j;
            }
        }

        i += number_found_index + 1;
        number_len -= number_found_index + 1;
        pattern_len -= 1;

        if pattern_len == 0 {
            break;
        }

        candidate_range_len = number_len - pattern_len;
        pos += 1;
    }

    candidate.iter().fold(0, |acc, &digit| acc * 10 + digit)
}

/// Part 2 — sums the largest joltage each bank can produce when exactly
/// twelve batteries are turned on.
///
/// See [`max_twelve_digit_value`] for the selection logic of the joltage.
pub fn total_twelve_digit_joltage(path: &PathBuf) -> i64 {
    sum_lines(path, |line| max_twelve_digit_value(&extract_digits(line)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::define_day_in_path;

    define_day_in_path!("03");

    mod extract_digits {
        use super::*;

        #[test]
        fn empty_string_returns_empty_vec() {
            assert_eq!(extract_digits(""), vec![]);
        }

        #[test]
        fn no_digits_returns_empty_vec() {
            assert_eq!(extract_digits("abcXYZ"), vec![]);
        }

        #[test]
        fn mixed_letters_and_digits() {
            assert_eq!(extract_digits("a1b2c3"), vec![1, 2, 3]);
        }

        #[test]
        fn digits_with_spaces() {
            assert_eq!(extract_digits("1 2 3"), vec![1, 2, 3]);
        }

        #[test]
        fn single_digit() {
            assert_eq!(extract_digits("5"), vec![5]);
        }

        #[test]
        fn digits_at_beginning_of_string() {
            assert_eq!(extract_digits("123abc"), vec![1, 2, 3]);
        }

        #[test]
        fn digits_at_end_of_string() {
            assert_eq!(extract_digits("abc123"), vec![1, 2, 3]);
        }

        #[test]
        fn zero_digit() {
            assert_eq!(extract_digits("0"), vec![0]);
        }

        #[test]
        fn multiple_zeros() {
            assert_eq!(extract_digits("00"), vec![0, 0]);
        }

        #[test]
        fn multiple_digits() {
            let expected = vec![1, 2, 3];
            assert_eq!(extract_digits("123"), expected);
        }

        #[test]
        fn slash_before_zero_is_excluded() {
            assert_eq!(extract_digits("/"), vec![]);
        }

        #[test]
        fn colon_after_nine_is_excluded() {
            assert_eq!(extract_digits(":"), vec![]);
        }

        #[test]
        fn boundary_chars_mixed_with_digits() {
            assert_eq!(extract_digits("/0:9/"), vec![0, 9]);
        }

        #[test]
        fn unicode_characters_do_not_produce_false_positives() {
            assert_eq!(extract_digits("é"), vec![]);
        }
    }

    // TODO
    mod sum_lines {
        use super::*;

        #[test]
        fn empty_file_never_calls_func() {
            assert_eq!(sum_lines(&path_for("empty_file.txt"), |_| 1), 0);
        }

        #[test]
        fn single_line_applies_func_once() {
            assert_eq!(
                sum_lines(&path_for("exactly_two_digits.txt"), |line| line.len()
                    as i64),
                2
            );
        }

        #[test]
        fn multiple_lines_are_accumulated_in_order() {
            assert_eq!(sum_lines(&path_for("multiple_lines.txt"), |_| 1), 3);
        }

        #[test]
        #[should_panic]
        fn missing_file_panics() {
            sum_lines(&path_for("does_not_exist.txt"), |_| 1);
        }
    }

    mod max_two_digit_value {
        use super::*;

        #[test]
        fn empty_vector_returns_zero() {
            assert_eq!(max_two_digit_value(&[]), 0);
        }

        #[test]
        fn single_digit_returns_itself() {
            assert_eq!(max_two_digit_value(&[7]), 7);
        }

        #[test]
        fn two_digits_return_number_unchanged() {
            assert_eq!(max_two_digit_value(&[4, 2]), 42);
        }

        #[test]
        fn two_digits_with_leading_zeros() {
            assert_eq!(max_two_digit_value(&[0, 5]), 5);
        }

        #[test]
        fn two_digits_both_zero() {
            assert_eq!(max_two_digit_value(&[0, 0]), 0);
        }
    }

    mod total_two_digit_joltage {
        use super::*;

        #[test]
        fn aoc_example() {
            assert_eq!(total_two_digit_joltage(&path_for("aoc_example.txt")), 357);
        }

        #[test]
        fn empty_file() {
            assert_eq!(total_two_digit_joltage(&path_for("empty_file.txt")), 0);
        }

        #[test]
        fn exactly_two_digits() {
            assert_eq!(
                total_two_digit_joltage(&path_for("exactly_two_digits.txt")),
                42
            );
        }

        #[test]
        fn descending_digits() {
            assert_eq!(total_two_digit_joltage(&path_for("descending.txt")), 98);
        }

        #[test]
        fn right_updated_independently() {
            assert_eq!(total_two_digit_joltage(&path_for("right_updated.txt")), 78);
        }

        #[test]
        fn zero_digits() {
            assert_eq!(total_two_digit_joltage(&path_for("with_zeros.txt")), 0);
        }
    }

    mod max_twelve_digit_value {
        use super::*;

        #[test]
        fn empty_vector_returns_zero() {
            assert_eq!(max_twelve_digit_value(&[]), 0);
        }

        #[test]
        fn twelve_digits_return_number_unchanged() {
            assert_eq!(
                max_twelve_digit_value(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2]),
                123456789012
            );
        }

        #[test]
        fn extra_leading_zeroes_skipped() {
            assert_eq!(
                max_twelve_digit_value(&[0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2]),
                123456789012
            );
        }

        #[test]
        fn multiple_zeroes_return_zero() {
            assert_eq!(
                max_twelve_digit_value(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
                0
            );
        }

        #[test]
        fn early_smaller_digit_skipped() {
            assert_eq!(
                max_twelve_digit_value(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2, 3]),
                234567890123
            );
        }

        #[test]
        fn high_digit_at_the_end() {
            assert_eq!(
                max_twelve_digit_value(&[9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 9]),
                987654321009
            );
        }

        #[test]
        fn multiple_skipped_digits() {
            assert_eq!(
                max_twelve_digit_value(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4, 5, 6]),
                567890123456
            );
        }

        #[test]
        fn less_than_twelve_digits_returns_zero() {
            assert_eq!(max_twelve_digit_value(&[1_i64; 11]), 0);
        }

        #[test]
        fn maximum_digits_leftmost_candidate_kept() {
            assert_eq!(
                max_twelve_digit_value(&[9, 9, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 8]),
                991111111118
            );
        }

        #[test]
        fn aoc_examples() {
            let cases: [(Vec<i64>, i64); 4] = [
                (
                    vec![9, 8, 7, 6, 5, 4, 3, 2, 1, 1, 1, 1, 1, 1, 1],
                    987654321111,
                ),
                (
                    vec![8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 9],
                    811111111119,
                ),
                (
                    vec![2, 3, 4, 2, 3, 4, 2, 3, 4, 2, 3, 4, 2, 7, 8],
                    434234234278,
                ),
                (
                    vec![8, 1, 8, 1, 8, 1, 9, 1, 1, 1, 1, 2, 1, 1, 1],
                    888911112111,
                ),
            ];

            for (i, (input, expected)) in cases.into_iter().enumerate() {
                assert_eq!(
                    max_twelve_digit_value(&input),
                    expected,
                    "Failed for case at index: {i}",
                )
            }
        }
    }

    mod total_twelve_digit_joltage {
        use super::*;

        #[test]
        fn aoc_example() {
            assert_eq!(
                total_twelve_digit_joltage(&path_for("aoc_example.txt")),
                3121910778619
            );
        }

        #[test]
        fn empty_file() {
            assert_eq!(total_twelve_digit_joltage(&path_for("empty_file.txt")), 0);
        }

        #[test]
        fn less_than_twelve_digits_returns_zero() {
            assert_eq!(
                total_twelve_digit_joltage(&path_for("less_than_twelve_digits.txt")),
                0
            );
        }

        #[test]
        fn multiple_lines() {
            assert_eq!(
                total_twelve_digit_joltage(&path_for("multiple_lines.txt")),
                1111111110123
            );
        }

        #[test]
        fn non_digits() {
            assert_eq!(
                total_twelve_digit_joltage(&path_for("non_digits.txt")),
                123456789012
            );
        }

        #[test]
        fn digits_are_not_combined_across_lines() {
            assert_eq!(
                total_twelve_digit_joltage(&path_for("digits_split_across_lines.txt")),
                0
            );
        }
    }
}

/// Alternative implementation of [`max_twelve_digit_value`] that is
/// more performant. Uses a monotonic stack. This function is unused
/// and only kept for reference.
#[allow(dead_code)]
fn find_largest_twelve_digits_fast(input: &str) -> Option<i64> {
    const TARGET_LEN: usize = 12;
    let bytes = input.as_bytes();
    let total_digits = bytes.iter().filter(|&&b| b.is_ascii_digit()).count();

    if total_digits < TARGET_LEN {
        return None;
    }

    // Maximum number of digits that are allowed to be dropped
    let mut drops_left = total_digits - TARGET_LEN;

    // Fixed u8 stack allocation
    let mut stack = [0u8; TARGET_LEN];
    let mut stack_len = 0;

    for &b in bytes {
        if b.is_ascii_digit() {
            let digit = b - b'0';

            // Pop smaller digits from stack if drops are still available
            while stack_len > 0 && drops_left > 0 && stack[stack_len - 1] < digit {
                stack_len -= 1;
                drops_left -= 1;
            }

            if stack_len < TARGET_LEN {
                stack[stack_len] = digit;
                stack_len += 1;
            } else if drops_left > 0 {
                // Discard current digit
                drops_left -= 1;
            }
        }
    }

    // Convert the array of digits into a single i64
    let result = stack
        .iter()
        .fold(0i64, |acc, &digit| acc * 10 + digit as i64);

    Some(result)
}
