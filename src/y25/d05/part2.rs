const INPUT: &str = include_str!("../../../inputs/y25/d05/input.txt");
// const INPUT: &str = include_str!("../../../inputs/y25/d05/example.txt");

pub fn main() {
    let data: Vec<&str> = INPUT.lines().collect();

    let mut range: Vec<(usize, usize)> = Vec::new();

    let mut res: usize = 0;

    for i in 0..data.len() {
        if data[i].is_empty() {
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

    // println!("Input: {:#?}", range);
    range.sort_by_key(|&(l, r)| (l, r));
    // println!("Sorted: {:#?}", range);

    let mut merge: Vec<(usize, usize)> = Vec::new();

    for (l, r) in range {
        if merge.is_empty() {
            merge.push((l, r));
        } else {
            //Compare Last Value with Value from Range
            let last = merge.last_mut().unwrap();

            //When ranges overlap -> merge, otherwise just add
            if l <= last.1 + 1 {
                last.1 = last.1.max(r);
            } else {
                merge.push((l, r));
            }
        }
    }
    // println!("{:#?}", merge);

    for (l, r) in merge {
        res += r - l + 1;
    }

    println!("Res: {}", res);
}
