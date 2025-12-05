const INPUT: &str = include_str!("../../../inputs/y25/d03/input.txt");

pub fn main() {
    let input_arr: Vec<String> = INPUT.lines().map(String::from).collect();
    let mut res = 0;

    for val in input_arr {
        let r = calculate_joltage(val.as_str());

        res += r;
        println!("{}: {} ---- {}", val, r, res);
    }

    println!("Res: {}", res);
}

fn calculate_joltage(battery: &str) -> u64 {
    let mut first: u32 = 0;
    let mut second: u32 = 0;

    for i in 0..battery.len() - 0 {
        let curr: u32 = battery
            .chars()
            .nth(i)
            .expect("value")
            .to_digit(10)
            .expect("digit");

        let next: u32 = match battery.chars().nth(i + 1) {
            Some(val) => val.to_digit(10).expect("digit"),
            None => 0,
        };
        if curr >= second {
            second = curr;

            // if second <= next {
            //     second = next;
            // }
        }

        // println!("++++++++++++++");
        // println!("c: {}, n: {}", curr, next);
        // println!("1: {}, 2: {}", first, second);

        if first <= second && next != 0 {
            first = second;
            second = next;
            // println!("----Switch!-----");
            // println!("1: {}, 2: {}", first, second);
        }
    }

    u64::from(first * 10 + second)
}

#[cfg(test)]
mod test {

    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(55, "55")]
    #[case(98, "987654321111111")]
    #[case(89, "811111111211119")]
    #[case(78, "234234234234278")]
    #[case(92, "818181911112111")]
    fn y25d03_test_joltage(#[case] expected: u64, #[case] battery: &str) {
        assert_eq!(expected, calculate_joltage(battery));
    }
}
