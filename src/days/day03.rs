use crate::days::utils;
use std::io::BufRead;
use std::path::PathBuf;

fn separate_string_to_digits(input: &str) -> Vec<i32> {
    input
        .bytes()
        .filter_map(|b| b.checked_sub(b'0'))
        .filter(|&d| d < 10)
        .map(|d| d as i32)
        .collect()
}

fn separate_string_to_digits_i64(input: &str) -> Vec<i64> {
    input
        .bytes()
        .filter_map(|b| b.checked_sub(b'0'))
        .filter(|&d| d < 10)
        .map(|d| d as i64)
        .collect()
}

fn find_largest_two_digits(digits_vector: &[i32]) -> (i32, i32) {
    if digits_vector.len() < 2 {
        if digits_vector.is_empty() {
            return (0, 0);
        }

        return (0, digits_vector[0]);
    }

    let mut left = digits_vector[0];
    let mut right = digits_vector[1];

    for (&current, &next) in digits_vector
        .iter()
        .zip(digits_vector.iter().skip(1))
        .skip(1)
    {
        if current > left {
            left = current;
            right = next;
        } else if next > right {
            right = next;
        }
    }

    (left, right)
}

pub fn calculate_two_digit_joltage(path: &PathBuf) -> i32 {
    let mut total_sum: i32 = 0;

    let reader = match utils::buffered_reader(path) {
        Ok(reader) => reader,
        Err(e) => {
            panic!("failed to open {}: {e}", path.display())
        }
    };

    for line in reader.lines() {
        let line = match line {
            Ok(line) => line,
            Err(e) => {
                eprintln!("Warning: skipping a line, read error: {e}");
                continue;
            }
        };
        let digits_vector = separate_string_to_digits(&line);
        let (left, right) = find_largest_two_digits(&digits_vector);
        total_sum += left * 10 + right;
    }

    total_sum
}

fn find_largest_twelve_digits(digits: &[i64]) -> Vec<i64> {
    let mut candidate = vec![0; 12];
    let mut pos = 0;
    let mut number_len = digits.len();
    let mut pattern_len = 12;
    let mut candidate_range_len = number_len - pattern_len;
    candidate[0] = 0;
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

    candidate
}

pub fn calculate_multi_digit_joltage(path: &PathBuf) -> i64 {
    let mut total_sum: i64 = 0;

    let reader = match utils::buffered_reader(path) {
        Ok(reader) => reader,
        Err(e) => {
            panic!("failed to open {}: {e}", path.display())
        }
    };

    for line in reader.lines() {
        let line = match line {
            Ok(line) => line,
            Err(e) => {
                eprintln!("Warning: skipping a line, read error: {e}");
                continue;
            }
        };
        let digits_vector = separate_string_to_digits_i64(&line);
        let result = find_largest_twelve_digits(&digits_vector);
        let result = result.iter().fold(0, |acc, &digit| acc * 10 + digit);
        total_sum += result;
    }

    total_sum
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::define_day_in_path;

    define_day_in_path!("03");

    mod separate_string_to_digits {
        use super::*;

        #[test]
        fn empty_string_returns_empty_vec() {
            assert_eq!(separate_string_to_digits(""), vec![]);
        }

        #[test]
        fn no_digits_returns_empty_vec() {
            assert_eq!(separate_string_to_digits("abcXYZ"), vec![]);
        }

        #[test]
        fn mixed_letters_and_digits() {
            assert_eq!(separate_string_to_digits("a1b2c3"), vec![1, 2, 3]);
        }

        #[test]
        fn digits_with_spaces() {
            assert_eq!(separate_string_to_digits("1 2 3"), vec![1, 2, 3]);
        }

        #[test]
        fn single_digit() {
            assert_eq!(separate_string_to_digits("5"), vec![5]);
        }

        #[test]
        fn digits_at_beginning_of_string() {
            assert_eq!(separate_string_to_digits("123abc"), vec![1, 2, 3]);
        }

        #[test]
        fn digits_at_end_of_string() {
            assert_eq!(separate_string_to_digits("abc123"), vec![1, 2, 3]);
        }

        #[test]
        fn zero_digit() {
            assert_eq!(separate_string_to_digits("0"), vec![0]);
        }

        #[test]
        fn multiple_zeros() {
            assert_eq!(separate_string_to_digits("00"), vec![0, 0]);
        }

        #[test]
        fn multiple_digits() {
            let expected = vec![1, 2, 3];
            assert_eq!(separate_string_to_digits("123"), expected);
        }

        #[test]
        fn slash_before_zero_is_excluded() {
            assert_eq!(separate_string_to_digits("/"), vec![]);
        }

        #[test]
        fn colon_after_nine_is_excluded() {
            assert_eq!(separate_string_to_digits(":"), vec![]);
        }

        #[test]
        fn boundary_chars_mixed_with_digits() {
            assert_eq!(separate_string_to_digits("/0:9/"), vec![0, 9]);
        }

        #[test]
        fn unicode_characters_do_not_produce_false_positives() {
            assert_eq!(separate_string_to_digits("é"), vec![]);
        }
    }

    mod find_largest_two_digits {
        use super::*;

        #[test]
        fn empty_vector_returns_zeros() {
            assert_eq!(find_largest_two_digits(&[]), (0, 0));
        }

        #[test]
        fn single_digit_returns_itself() {
            assert_eq!(find_largest_two_digits(&[7]), (0, 7));
        }

        #[test]
        fn two_digits_returns_pair_unchanged() {
            assert_eq!(find_largest_two_digits(&[4, 2]), (4, 2));
        }

        #[test]
        fn two_digits_with_leading_zero() {
            assert_eq!(find_largest_two_digits(&[0, 5]), (0, 5));
        }

        #[test]
        fn two_digits_both_zero() {
            assert_eq!(find_largest_two_digits(&[0, 0]), (0, 0));
        }
    }

    mod calculate_two_digit_joltage {
        use super::*;

        #[test]
        fn aoc_example() {
            assert_eq!(
                calculate_two_digit_joltage(&path_for("aoc_example.txt")),
                357
            );
        }

        #[test]
        fn empty_file() {
            assert_eq!(calculate_two_digit_joltage(&path_for("empty_file.txt")), 0);
        }

        #[test]
        fn exactly_two_digits() {
            assert_eq!(
                calculate_two_digit_joltage(&path_for("exactly_two_digits.txt")),
                42
            );
        }

        #[test]
        fn descending_digits() {
            assert_eq!(calculate_two_digit_joltage(&path_for("descending.txt")), 98);
        }

        #[test]
        fn right_updated_independently() {
            assert_eq!(
                calculate_two_digit_joltage(&path_for("right_updated.txt")),
                78
            );
        }

        #[test]
        fn zero_digits() {
            assert_eq!(calculate_two_digit_joltage(&path_for("with_zeros.txt")), 0);
        }
    }
}
