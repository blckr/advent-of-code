use std::collections::HashMap;

const INPUT: &str = include_str!("../../../inputs/y25/d07/input.txt");
// const INPUT: &str = include_str!("../../../inputs/y25/d07/example.txt");

pub enum Calculation {
    Recursive,
    Efficient,
}

pub fn main(calc_type: Calculation) {
    let data: Vec<Vec<char>> = INPUT.lines().map(|v| v.chars().collect()).collect();

    let start_col = data[0].iter().position(|&c| c == 'S').unwrap();

    println!("Total Rows: {}", data.len());

    let mut result = 0;

    match calc_type {
        Calculation::Recursive => {
            let full_tree = populate_tree(data.clone());

            let mut memo = HashMap::new();
            result = build_tree(&full_tree, 2, start_col, &mut memo);
        }
        Calculation::Efficient => {
            let result_vec = populate_tree_numbers(data);

            for val in &result_vec[result_vec.len() - 1] {
                result += val;
            }
        }
    }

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

    // for row in 0..row_len {
    //     for col in 0..col_len {
    //         print!("{}", data[row][col]);
    //     }
    //     println!("");
    // }

    data
}

// Recursive and slow solution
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

// Fast and Non-Recursive Solution
fn populate_tree_numbers(data: Vec<Vec<char>>) -> Vec<Vec<usize>> {
    let row_len = data.len();
    let col_len = data[0].len();

    let mut number_tree: Vec<Vec<usize>> = Vec::new();

    for _ in 0..row_len {
        number_tree.push(vec![0; col_len]);
    }

    for i in 0..col_len {
        if data[0][i] == 'S' {
            number_tree[0][i] = 1;
        }
    }

    for row in 1..row_len {
        for col in 0..col_len {
            match data[row][col] {
                '^' => {
                    number_tree[row][col - 1] += number_tree[row - 1][col];
                    number_tree[row][col + 1] += number_tree[row - 1][col];
                }
                '.' => {
                    number_tree[row][col] += number_tree[row - 1][col];
                }
                _ => {}
            }
        }
    }

    // for row in 0..row_len {
    //     for col in 0..col_len {
    //         print!("{:>2} ", number_tree[row][col]);
    //     }
    //     println!("");
    // }

    number_tree
}
