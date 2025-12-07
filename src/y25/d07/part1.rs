const INPUT: &str = include_str!("../../../inputs/y25/d07/input.txt");
// const INPUT: &str = include_str!("../../../inputs/y25/d07/example.txt");

pub fn main() {
    let mut data: Vec<Vec<char>> = INPUT.lines().map(|v| v.chars().collect()).collect();

    let row_len = data.len();
    let col_len = data[0].len();

    let mut split_count = 0;

    for row in 1..row_len {
        for col in 0..col_len {
            match data[row][col] {
                '^' => match data[row - 1][col] {
                    '|' => {
                        data[row][col - 1] = '|';
                        data[row][col + 1] = '|';
                        split_count += 1;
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

    println!("\nSplits: {}", split_count);

    // println!("{:#?}", data);
}
