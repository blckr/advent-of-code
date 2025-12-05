const INPUT: &str = include_str!("../../../inputs/y25/d03/input.txt");

pub fn main() {
    let input_arr: Vec<String> = INPUT.lines().map(String::from).collect();
    let mut res = 0u64;

    for val in input_arr {
        let r = calculate_joltage(val.as_str());
        res += r;
        println!("{}: {} ---- {}", val, r, res);
    }

    println!("Res: {}", res);
}

fn calculate_joltage(battery: &str) -> u64 {
    let n = battery.len() as u64;

    let mut result = String::new();
    let mut pos: u64 = 0;
    let mut remaining: u64 = 12;

    while remaining > 0 {
        // Max Length - Current Position - Last X Digits
        let max_skip = n - pos - remaining;

        let mut max_digit: u64 = 0;
        let mut max_position = pos;
        let search_end = (pos + max_skip + 1).min(n);

        // From current position to end
        for i in pos..search_end {
            if let Some(ch) = battery.chars().nth(i as usize) {
                let digit = (ch as u64) - ('0' as u64);
                if digit > max_digit {
                    max_digit = digit;
                    max_position = i;
                }
            }
        }

        result.push_str(&max_digit.to_string());
        pos = max_position + 1;
        remaining -= 1;
    }

    result.parse::<u64>().unwrap_or(0)
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(987654321111, "987654321111111")]
    #[case(811111111119, "811111111111119")]
    #[case(434234234278, "234234234234278")]
    #[case(888911112111, "818181911112111")]
    fn y25d03_test_joltage(#[case] expected: u64, #[case] battery: &str) {
        assert_eq!(expected, calculate_joltage(battery));
    }
}
