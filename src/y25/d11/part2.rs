use std::collections::HashMap;

type Key = (String, bool, bool);

pub fn main(input: &str) -> usize {
    let _dummy = input;
    let data: Vec<&str> = input.lines().collect();
    let mut map: HashMap<String, Vec<String>> = HashMap::new();

    println!("Parsing Data....");
    for d in data {
        let (from, rest) = d.split_once(':').unwrap();
        let target: Vec<String> = rest.split_whitespace().map(|r| r.to_string()).collect();
        map.insert(from.to_string(), target);
    }
    // println!("{map:?}");
    //
    let mut memo = HashMap::new();

    println!("Following all Paths...");
    follow_path("svr", &map, false, false, &mut memo)
}

fn follow_path(
    from: &str,
    map: &HashMap<String, Vec<String>>,
    fft: bool,
    dac: bool,
    memo: &mut HashMap<Key, usize>,
) -> usize {
    // println!("{from}");
    //
    let key = (from.to_string(), fft, dac);
    if let Some(&result) = memo.get(&key) {
        return result;
    }

    let target = map.get(from).unwrap();
    let mut res = 0;
    for t in target {
        // println!("{from} -> {t}");
        match t.as_str() {
            "out" => {
                if fft && dac {
                    res += 1;
                }
            }
            "fft" => {
                res += follow_path(t, map, true, dac, memo);
            }
            "dac" => {
                res += follow_path(t, map, fft, true, memo);
            }
            _ => res += follow_path(t, map, fft, dac, memo),
        }
    }
    memo.insert(key, res);
    res
}
