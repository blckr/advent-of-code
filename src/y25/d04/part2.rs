const INPUT: &str = include_str!("../../../inputs/y25/d04/input.txt");
// const INPUT: &str = include_str!("../../../pkgs/y25/d04/example.txt");

pub fn main() {
    let mut field: Vec<Vec<char>> = INPUT.lines().map(|line| line.chars().collect()).collect();

    let mut res = 0;
    let mut found_accessible = true;

    while found_accessible {
        found_accessible = false;

        for y in 0..field.len() {
            for x in 0..field[y].len() {
                if field[y][x] == '@' && find_adjacent(&field, x as i32, y as i32) < 4 {
                    field[y][x] = '.';
                    res += 1;
                    found_accessible = true;
                }
            }
        }
    }

    println!("Total removed: {}", res);
}

fn find_adjacent(field: &Vec<Vec<char>>, pos_x: i32, pos_y: i32) -> usize {
    let mut adjacent = 0;

    for y in pos_y - 1..=pos_y + 1 {
        for x in pos_x - 1..=pos_x + 1 {
            if x == pos_x && y == pos_y {
                continue;
            }

            if x < 0 || y < 0 {
                continue;
            }

            if y as usize >= field.len() || x as usize >= field[y as usize].len() {
                continue;
            }

            adjacent += get_value(field[y as usize][x as usize]);
        }
    }

    adjacent
}

fn get_value(val: char) -> usize {
    match val {
        '@' => 1,
        '.' => 0,
        _ => 0,
    }
}
