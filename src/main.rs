use std::env;

mod day_01;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <day>.<part>", args[0]);
        eprintln!("Example: {} 1.1 (Day 1, Part 1)", args[0]);
        std::process::exit(1);
    }

    let project: &str = args[1].as_str();

    match project {
        "1.1" => day_01::part1::main(),
        "1.2" => day_01::part2::main(),

        "1" => day_01::part1::main(),

        _ => eprintln!("<Day>.<Part> -> seperated by a point"),
    }
}
