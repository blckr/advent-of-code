pub fn main(input: &str) -> usize {
    let data: Vec<&str> = input.lines().collect();

    let mut range: Vec<(usize, usize)> = Vec::new();
    let mut position = 0;

    let mut res = 0;

    println!("Ingredient Ranges");

    for i in 0..data.len() {
        if data[i].is_empty() {
            position = i;
            println!("STOP at {}", position);
            break;
        }

        println!("{}", data[i]);
        let a: &str;
        let b: &str;

        (a, b) = data[i].split_once('-').unwrap();

        let num_a = a.parse().unwrap_or(0);
        let num_b = b.parse().unwrap_or(0);

        range.push((num_a, num_b));
    }

    for i in position + 1..data.len() {
        // println!("{}", data[i]);

        if check_if_in_range(data[i].parse().unwrap_or(0), &range) {
            // println!("{} is in range : )", data[i]);
            res += 1;
        }
    }

    println!("There are {} ingredients in the allowed ranges", res);
    res as usize
}

fn check_if_in_range(val: usize, range: &Vec<(usize, usize)>) -> bool {
    for i in 0..range.len() {
        if range[i].0 <= val && val <= range[i].1 {
            return true;
        }
    }
    false
}
