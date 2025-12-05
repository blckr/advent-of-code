const INPUT: &str = include_str!("../../../inputs/y25/d02/input.txt");

pub fn main() {
    let mut result = 0;

    let input_vec: Vec<&str> = INPUT.split(',').collect();

    for range in input_vec.iter() {
        if let Some((start, end)) = range.split_once('-') {
            println!("Start: {}", start);
            println!("End: {}", end);

            let start_val: u64 = match start.trim().parse() {
                Ok(val) => val,
                Err(e) => {
                    eprintln!("Failed to parse start {}, {}", start, e);
                    continue;
                }
            };
            let end_val: u64 = match end.trim().parse() {
                Ok(val) => val,
                Err(e) => {
                    eprintln!("Failed to parse end {}, {}", end, e);
                    continue;
                }
            };

            for val in start_val..end_val + 1 {
                println!("{}", val);
                if is_invalid(val) {
                    result += val;
                }
            }
        }
    }

    println!("Result: {}", result);
}

fn is_invalid(value: u64) -> bool {
    // let val_len = value.ilog10() + 1;

    let val_str = value.to_string();
    let (val1, val2) = val_str.split_at(val_str.len() / 2);

    val1 == val2
}

#[cfg(test)]
mod test {

    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(true, 55)]
    #[case(true, 22)]
    #[case(true, 1010)]
    #[case(true, 1188511885)]
    #[case(true, 222222)]
    #[case(true, 38593859)]
    fn y25d02_test_duplicate(#[case] expected: bool, #[case] value: u64) {
        assert_eq!(expected, is_invalid(value));
    }
}
