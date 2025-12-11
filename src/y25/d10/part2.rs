use good_lp::{
    Expression, ProblemVariables, Solution, SolverModel, constraint, default_solver, variable,
};

pub fn main(input: &str) -> usize {
    let data_lines: Vec<&str> = input.lines().collect();
    println!("Parsing Data");
    let machine_list = parse(data_lines);

    let mut presses = 0;

    println!("Using good_lp to solve a linear equation");
    for machine in machine_list {
        let p = solve_joltage(&machine);
        // println!("Press: {p}");
        presses += p;
    }

    presses
}

fn solve_joltage(machine: &Machine) -> usize {
    // Using good_lp to solve this equation
    // Counter 0: [0, 0, 0, 0, 1, 1] · x = 3
    // Counter 1: [0, 1, 0, 0, 0, 1] · x = 5
    // Counter 2: [0, 0, 1, 1, 1, 0] · x = 4
    // Counter 3: [1, 1, 0, 1, 0, 0] · x = 7

    let n_buttons = machine.wiring.len();
    let n_counters = machine.joltage.len();

    if machine.joltage.iter().all(|&x| x == 0) {
        return 0;
    }

    let mut vars = Vec::new();
    let mut problem = ProblemVariables::new();

    // For the example we now have 4 variables
    // Each Variable represents pressing a counter
    for _i in 0..n_buttons {
        vars.push(problem.add(variable().integer().min(0)));
    }

    // Objective represents: x0 + x1 + x2 + x3
    let objective: Expression = vars.iter().sum();
    // Objective is to minimize the the variable objective
    let mut formulation = problem.minimise(objective).using(default_solver);

    // Add constraints: for each counter, sum of button presses must equal target
    // x4 + x5 = 3
    // x1 + x5 = 5
    // x2 + x3 + x4 = 4
    // x0 + x1 + x3 = 7
    for counter_idx in 0..n_counters {
        let target = machine.joltage[counter_idx] as f64;

        let mut counter_expr = Expression::from(0.0);
        for (button_idx, button_wiring) in machine.wiring.iter().enumerate() {
            if button_wiring.contains(&counter_idx) {
                counter_expr = counter_expr + vars[button_idx];
            }
        }

        formulation = formulation.with(constraint!(counter_expr == target));
    }

    // Solve Formula
    let solution = formulation.solve();

    match solution {
        Ok(sol) => {
            // Sum up all Variables to get how often we need to press
            let total_presses: f64 = vars.iter().map(|&v| sol.value(v)).sum();
            total_presses.round() as usize
        }
        Err(e) => {
            eprintln!("No solution found: {:?}", e);
            0
        }
    }
}

#[derive(Debug, Clone)]
struct Machine {
    wiring: Vec<Vec<usize>>,
    joltage: Vec<usize>,
}

fn parse(input: Vec<&str>) -> Vec<Machine> {
    let mut machine_list: Vec<Machine> = Vec::new();
    for data in input {
        let parts: Vec<&str> = data
            .split(|c| c == '[' || c == ']' || c == '{' || c == '}')
            .collect();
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
            wiring: wir,
            joltage: jol,
        };
        machine_list.push(mach);
    }
    machine_list
}
