const INPUT: &str = include_str!("../../../inputs/y25/d06/input.txt");
// const INPUT: &str = include_str!("../../../inputs/y25/d06/example.txt");

pub fn main() {
    let data: Vec<Vec<char>> = INPUT.lines().map(|line| line.chars().collect()).collect();

    // println!("{:#?}", data);

    let num_rows = data.len() - 1;
    let num_cols = data[0].len();

    let mut operator: Vec<char> = Vec::new();
    let mut numbers: Vec<String> = Vec::new();

    // Get the Operators
    for op_number in 0..data[num_rows].len() {
        match data[num_rows][op_number] {
            '*' => operator.push('*'),
            '+' => operator.push('+'),
            _ => {}
        }
    }

    // Get the Values from its weird order
    for col in 0..num_cols {
        let mut value: String = String::new();

        for row in 0..num_rows {
            match data[row][col] {
                ' ' => {}
                ch => value.push(ch),
            }
        }

        println!("{}", value);
        numbers.push(value);
    }

    // println!("{:?}", numbers);
    // println!("{:?}", operator);

    // Dummy Value so the next loop reaches the if-statement so the calculation gets completed
    numbers.push("".to_owned());

    // Loop to calculate Values with the fitting operator
    let mut res_calc_total = 0;
    let mut res_calc_now = 0;
    let mut op_cnt = 0;
    for calc in numbers {
        println!(
            "|--| Op: {:>1}, Calc: {:>5} |--| now: {:>12} |--| total: {:>12} |--|",
            operator[op_cnt], calc, res_calc_now, res_calc_total
        );

        if calc == "" {
            op_cnt += 1;
            res_calc_total += res_calc_now;
            res_calc_now = 0;
            continue;
        }

        let calc_num: i64 = calc.parse().unwrap();

        match operator[op_cnt] {
            '*' => {
                if res_calc_now == 0 {
                    res_calc_now = 1;
                }
                res_calc_now *= calc_num;
            }
            '+' => res_calc_now += calc_num,
            _ => {}
        }
    }

    println!("Res: {}", res_calc_total);
}
