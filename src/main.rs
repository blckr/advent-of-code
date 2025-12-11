use std::{env, fs};

mod y25;

pub enum Calculation {
    Recursive,
    Efficient,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <year>.<day>.<part>", args[0]);
        eprintln!("Example: {} 1.1 (Year 2025, Day 1, Part 1)", args[0]);
        std::process::exit(1);
    }

    let project: &str = args[1].as_str();

    let project_arr: Vec<&str> = args[1].split('.').collect();

    let year = project_arr[0].parse().unwrap_or(0);
    let day = project_arr[1].parse().unwrap_or(0);
    let part = project_arr[2].parse().unwrap_or(0);

    println!("{}", FERRIS);
    println!("++++++++++++++++++++++++++++++++++++++++++");
    println!("Running Project {}.{}.{}", year, day, part);

    let mut input_string = format!("inputs/y{:02}/d{:02}/input.txt", year, day);

    let mut calculation_method: Calculation = Calculation::Efficient;

    // Argument Parser
    for arg in &args[2..] {
        if let Some((key, value)) = arg.split_once('=') {
            match key {
                "--method" => match value {
                    "efficient" => calculation_method = Calculation::Efficient,
                    "recursive" => calculation_method = Calculation::Recursive,
                    _ => eprintln!(
                        "The Value {value} is not supported, use 'efficient' or 'recursive'"
                    ),
                },
                "--data" => match value {
                    "input" => {}
                    "example" => {
                        input_string = format!("inputs/y{:02}/d{:02}/example.txt", year, day)
                    }
                    _ => eprintln!("The Value {value} is not supported, use 'input' or 'example"),
                },
                "--path" => input_string = value.to_string(),
                _ => eprintln!(
                    "The Key {key} is not supported\nSupported Keys are: --method, --data, --path"
                ),
            }
        }
    }

    println!("Reading file at: {input_string}");

    let data_string: String = match fs::read_to_string(&input_string) {
        Ok(v) => v,
        Err(e) => {
            panic!("Invalid File: {}", e);
        }
    };
    let data = &data_string;
    println!("++++++++++++++++++++++++++++++++++++++++++");

    let mut solution: usize = 0;
    match project {
        "25.1.1" => solution = y25::d01::part1::main(data),
        "25.1.2" => solution = y25::d01::part2::main(data),
        "25.2.1" => solution = y25::d02::part1::main(data),
        "25.2.2" => solution = y25::d02::part2::main(data),
        "25.3.1" => solution = y25::d03::part1::main(data),
        "25.3.2" => solution = y25::d03::part2::main(data),
        "25.4.1" => solution = y25::d04::part1::main(data),
        "25.4.2" => solution = y25::d04::part2::main(data),
        "25.5.1" => solution = y25::d05::part1::main(data),
        "25.5.2" => solution = y25::d05::part2::main(data),
        "25.6.1" => solution = y25::d06::part1::main(data),
        "25.6.2" => solution = y25::d06::part2::main(data),
        "25.7.1" => solution = y25::d07::part1::main(data),
        "25.7.2" => solution = y25::d07::part2::main(data, calculation_method),
        "25.8.1" => solution = y25::d08::part1::main(data),
        "25.8.2" => solution = y25::d08::part2::main(data),
        "25.9.1" => solution = y25::d09::part1::main(data),
        "25.9.2" => solution = y25::d09::part2::main(data),
        "25.10.1" => solution = y25::d10::part1::main(data),
        "25.10.2" => solution = y25::d10::part2::main(data),
        "25.11.1" => solution = y25::d11::part1::main(data),
        "25.11.2" => solution = y25::d11::part2::main(data),
        "25.12.1" => solution = y25::d12::part1::main(data),
        "25.12.2" => solution = y25::d12::part2::main(data),

        _ => eprintln!("<Year (Last 2 Digits)>.<Day>.<Part> -> seperated by a point"),
    }
    println!("++++++++++++++++++++++++++++++++++++++++++");
    println!("The solution for {project} is: {solution}");
}
const FERRIS: &'static str = r#"
        _
       * |\                           
         |  \               
    █ █  =====  █ █         
    ▀█  ▄█████▄  █▀      Advent of Code
     ▀▄███▀█▀███▄▀       by blckr
     ▄▀███▀▀▀███▀▄ 
     █ ▄▀▀▀▀▀▀▀▄ █       written in Rust
    "#;
