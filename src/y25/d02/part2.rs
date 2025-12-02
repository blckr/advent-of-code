const INPUT: &str = include_str!("../../../pkgs/y25/d02/input.txt");

pub fn main() {
    let mut result = 0;

    let input_vec: Vec<&str> = INPUT.split(',').collect();

    println!("Yeah, lets wait ....");

    for range in input_vec.iter() {
        if let Some((start, end)) = range.split_once('-') {
            // println!("Start: {}", start);
            // println!("End: {}", end);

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
    let val_len = val_str.len();

    for splt in 1..(val_len / 2) + 1 {
        let splits: Vec<&str> = val_str
            .as_bytes()
            .chunks(splt)
            .filter_map(|chunk| std::str::from_utf8(chunk).ok())
            .collect();

        // println!("Splits: {:#?}", splits);

        if splits.iter().last().map(|ele| ele.len()) != Some(splt) {
            continue;
        }

        for i in 0..splits.len() - 1 {
            if splits.iter().nth(i) == splits.iter().nth(i + 1) {
                println!(
                    // "splt: {}, Split i: {}, Ele1: {:?}, Ele2: {:?}",
                    // splt,
                    // i,
                    // splits.iter().nth(i),
                    // splits.iter().nth(i + 1)
                );

                if i == splits.len() - 2 {
                    // println!("Return true;");
                    return true;
                }
                continue;
            } else {
                break;
            }
        }
    }

    return false;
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
    #[case(true, 565656)]
    #[case(false, 1234)]
    #[case(true, 123123123)]
    #[case(true, 12341234123412341234)]
    fn y25d02_test_duplicate(#[case] expected: bool, #[case] value: u64) {
        assert_eq!(expected, is_invalid(value));
    }
}
