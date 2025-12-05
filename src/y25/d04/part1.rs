const INPUT: &str = include_str!("../../../inputs/y25/d04/input.txt");
// const INPUT: &str = include_str!("../../../pkgs/y25/d04/example.txt");

pub fn main() {
    let input_arr: Vec<&str> = INPUT.lines().collect();
    let mut res = 0;

    for y in 0..input_arr.len() {
        // Changed: <= to <
        for x in 0..input_arr[0].len() {
            // Changed: <= to <
            if 4 > find_adjacent(&input_arr, x as i32, y as i32)
                && Some('@') == input_arr[y].chars().nth(x)
            {
                res += 1;
            }
        }
    }

    println!("Res: {}", res);
}

fn find_adjacent(field: &[&str], pos_x: i32, pos_y: i32) -> usize {
    let mut adjacent = 0;

    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }

            let x = pos_x + dx;
            let y = pos_y + dy;

            if x < 0 || y < 0 {
                continue;
            }

            if y as usize >= field.len() || x as usize >= field[y as usize].len() {
                continue;
            }

            adjacent += get_value(field[y as usize].chars().nth(x as usize));
        }
    }

    adjacent
}

fn get_value(val: Option<char>) -> usize {
    match val {
        Some('@') => 1,
        _ => 0,
    }
}
