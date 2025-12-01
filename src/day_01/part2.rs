const INPUT: &str = include_str!("../../pkgs/day_01/input.txt");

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

fn count(direction: &str, count: i64, mut position: i64) -> (i64, i64) {
    let mut clicks = 0;

    for _n in 0..count {
        match direction {
            "R" => position += 1,
            "L" => position -= 1,
            _ => panic!("invalid direction"),
        }

        if position == -1 {
            position = 99;
        }
        if position == 100 {
            position = 0;
        }

        if position == 0 {
            clicks += 1;
            println!("*click*");
        }
    }

    (position, clicks)
}
