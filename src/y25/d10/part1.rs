pub fn main(input: &str) -> usize {
    let data_lines: Vec<&str> = input.lines().collect();
    println!("Parsing Data");
    let machine_list = parse(data_lines);

    let mut presses = 0;

    println!("BFS for every machine");
    for machine in machine_list {
        let p = solve_machine(&machine);
        // println!("Press: {p}");
        presses += p;
    }

    presses
}

fn solve_machine(machine: &Machine) -> usize {
    let n_buttons = machine.wiring.len();

    let mut combinations: Vec<usize> = (0..(1 << n_buttons)).collect();
    combinations.sort_by_key(|&presses| presses.count_ones());

    for presses in combinations {
        let mut state = vec![0; machine.target.len()];
        let mut count = 0;
        for button in 0..n_buttons {
            if (presses >> button) & 1 == 1 {
                count += 1;
                for &light in &machine.wiring[button] {
                    state[light] ^= 1;
                }
            }
        }

        if state == machine.target {
            return count;
        }
    }
    0
}

#[derive(Debug, Clone)]
struct Machine {
    target: Vec<u8>,
    wiring: Vec<Vec<usize>>,
    _joltage: Vec<usize>,
}

fn parse(input: Vec<&str>) -> Vec<Machine> {
    let mut machine_list: Vec<Machine> = Vec::new();
    for data in input {
        let parts: Vec<&str> = data
            .split(|c| c == '[' || c == ']' || c == '{' || c == '}')
            .collect();
        // println!("{:?}", parts);
        let tar_c: Vec<char> = parts[1].chars().collect();
        let mut tar: Vec<u8> = Vec::new();
        for t in tar_c {
            match t {
                '#' => tar.push(1),
                '.' => tar.push(0),
                _ => panic!("What happened here? Whoooooooops"),
            }
        }
        let wir: Vec<Vec<usize>> = parts[2]
            .split_whitespace()
            .map(|group| {
                group
                    .trim_matches('(')
                    .trim_matches(')')
                    .split(',')
                    .filter_map(|s| s.trim().parse().ok())
                    .collect()
            })
            .collect();
        let jol: Vec<usize> = parts[3]
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        let mach = Machine {
            target: tar.clone(),
            wiring: wir,
            _joltage: jol,
        };
        machine_list.push(mach);
    }
    machine_list
}
