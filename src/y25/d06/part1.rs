const INPUT: &str = include_str!("../../../inputs/y25/d06/input.txt");
// const INPUT: &str = include_str!("../../../inputs/y25/d06/example.txt");

pub fn main() {
    let data: Vec<Vec<&str>> = INPUT
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();

    println!("{:#?}", data);

    let num_rows = data.len() - 1;
    let num_cols = data[0].len();

    let mut result: Vec<i64> = Vec::new();

    for col in 0..num_cols {
        let operator = data[num_rows][col];

        let mut res = 0;

        for row in 0..num_rows {
            let val: i64 = data[row][col].parse().unwrap();

            match operator {
                "*" => {
                    if res == 0 {
                        res = 1;
                    }
                    res *= val
                }
                "+" => res += val,
                _ => {}
            }
        }

        result.push(res);
    }

    println!("{:#?}", result);

    let mut calc_res = 0;

    for calculation in result {
        calc_res += calculation;
    }

    println!("calc_res: {}", calc_res);
}
