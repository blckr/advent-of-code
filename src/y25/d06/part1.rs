pub fn main(input: &str) -> usize {
    let data: Vec<Vec<&str>> = input
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();

    // println!("{:#?}", data);
    println!("Trash Compactor");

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

    // println!("{:#?}", result);

    let mut calc_res = 0;

    for calculation in result {
        calc_res += calculation;
    }

    println!("The Math Solution is: {}", calc_res);
    calc_res as usize
}
