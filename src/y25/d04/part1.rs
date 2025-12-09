pub fn main(input: &str) -> usize {
    let input_arr: Vec<&str> = input.lines().collect();
    let mut res = 0;

    println!(
        "The field is {}x{}={} large",
        input_arr.len(),
        input_arr[0].len(),
        input_arr.len() * input_arr[0].len()
    );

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

    res as usize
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
