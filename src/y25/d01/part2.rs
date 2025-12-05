const INPUT: &str = include_str!("../../../inputs/y25/d01/input.txt");

pub fn main() {
    let input_vec: Vec<String> = INPUT.lines().map(String::from).collect();

    let mut position = 50;
    let mut clicks = 0;

    for line in input_vec.iter() {
        let (dir_str, cnt_str) = line.split_at(1);

        let cnt = cnt_str.parse().unwrap();

        let ret = count(dir_str, cnt, position);

        println!("{}: {} ---> {}", line, position, ret.0);

        position = ret.0;
        clicks += ret.1;
    }
    println!("Sol: {}", clicks);
}

fn count(direction: &str, mut count: i64, position: i64) -> (i64, i64) {
    match direction {
        "R" => (),
        "L" => count = -count,
        _ => (),
    }

    let long_position = count + position;
    let mut clicks = (long_position / 100).abs();

    let new_position = long_position.rem_euclid(100);

    // Weird Edgecase for Wrap
    // if starting position = 0 and we do a left wrap around, we have to add one
    if position != 0 && long_position <= 0 {
        clicks += 1;
    }

    (new_position, clicks)
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case((50,0), "L", 0, 50)]
    #[case((82,1), "L", 88, 70)]
    #[case((50,0), "L", 50, 0)]
    #[case((20,1), "R", 50, 70)]
    #[case((50,0), "L", 50, 0)]
    #[case((1,2), "L", 200, 1)]
    #[case((20,0), "R", 20, 0)]
    #[case((1,1), "R", 2, 99)]
    #[case((20,0), "L", 50, 70)]
    fn y25d01_count_test(
        #[case] expected: (i64, i64),
        #[case] direction: &str,
        #[case] spin: i64,
        #[case] start_position: i64,
    ) {
        assert_eq!(expected, count(direction, spin, start_position));
    }
}

// fn count(direction: &str, count: i64, mut position: i64) -> (i64, i64) {
//     let mut clicks = 0;

//     for _n in 0..count {
//         match direction {
//             "R" => position += 1,
//             "L" => position -= 1,
//             _ => panic!("invalid direction"),
//         }

//         if position == -1 {
//             position = 99;
//         }
//         if position == 100 {
//             position = 0;
//         }

//         if position == 0 {
//             clicks += 1;
//             println!("*click*");
//         }
//     }

//     (position, clicks)
// }
