pub fn main(input: &str) -> usize {
    let mut data: Vec<Vec<char>> = input.lines().map(|v| v.chars().collect()).collect();
    println!("Laboratories");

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

    // for row in 0..row_len {
    //     for col in 0..col_len {
    //         print!("{}", data[row][col]);
    //     }
    //     println!("");
    // }

    println!("The beam gets split {} times", split_count);
    split_count as usize

    // println!("{:#?}", data);
}
