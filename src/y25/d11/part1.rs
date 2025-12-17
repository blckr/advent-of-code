use std::collections::HashMap;

pub fn main(input: &str) -> usize {
    let _dummy = input;
    let data: Vec<&str> = input.lines().collect();
    let mut map: HashMap<String, Vec<String>> = HashMap::new();

    println!("Parsing Data....");
    for d in data {
        let (from, rest) = d.split_once(':').unwrap();
        let target: Vec<String> = rest.split_whitespace().map(|r| r.to_string()).collect();
        // println!("From: {from}");
        // println!("To: {target:?}");
        map.insert(from.to_string(), target);
    }
    // println!("{map:?}");

    println!("Following all Paths...");
    follow_path("you", "out", &map)
}

fn follow_path(from: &str, goal: &str, map: &HashMap<String, Vec<String>>) -> usize {
    let target = map.get(from).unwrap();

    let mut res = 0;
    for t in target {
        // println!("{from} -> {t}");
        if t == goal {
            return 1;
        }
        res += follow_path(t, goal, map);
    }
    res
}
