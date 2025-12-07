use std::collections::HashMap;

const INPUT: &str = include_str!("../../../inputs/y25/d07/input.txt");
// const INPUT: &str = include_str!("../../../inputs/y25/d07/example.txt");

pub fn main() {
    let data: Vec<Vec<char>> = INPUT.lines().map(|v| v.chars().collect()).collect();

    let start_col = data[0].iter().position(|&c| c == 'S').unwrap();

    println!("Total Rows: {}", data.len());

    let mut full_tree = data.clone();
    full_tree = populate_tree(full_tree);

    let mut memo = HashMap::new();
    let result = build_tree(&full_tree, 2, start_col, &mut memo);

    println!("Timelines: {}", result);
}

fn populate_tree(mut data: Vec<Vec<char>>) -> Vec<Vec<char>> {
    let row_len = data.len();
    let col_len = data[0].len();

    for row in 1..row_len {
        for col in 0..col_len {
            match data[row][col] {
                '^' => match data[row - 1][col] {
                    '|' => {
                        data[row][col - 1] = '|';
                        data[row][col + 1] = '|';
                    }
                    _ => {}
                },
                '.' => match data[row - 1][col] {
                    'S' => data[row][col] = '|',
                    '|' => data[row][col] = '|',
                    _ => {}
                },
                '|' => {}
                _ => {}
            }
        }
    }

    for row in 0..row_len {
        for col in 0..col_len {
            print!("{}", data[row][col]);
        }
        println!("");
    }

    data
}

fn build_tree(
    data_copy: &Vec<Vec<char>>,
    row: usize,
    col: usize,
    memo: &mut HashMap<(usize, usize), usize>,
) -> usize {
    let row_len = data_copy.len();
    let col_len = data_copy[0].len();

    if row >= row_len {
        return 1;
    }

    if let Some(&result) = memo.get(&(row, col)) {
        return result;
    }

    let result = if data_copy[row][col] == '^' {
        let left = if col > 0 {
            build_tree(data_copy, row + 2, col - 1, memo)
        } else {
            0
        };
        let right = if col < col_len - 1 {
            build_tree(data_copy, row + 2, col + 1, memo)
        } else {
            0
        };

        return left + right;
    } else {
        build_tree(data_copy, row + 2, col, memo)
    };

    memo.insert((row, col), result);
    result
}
