use std::env;

use crate::y25::d07::part2::Calculation;

mod y25;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <year>.<day>.<part>", args[0]);
        eprintln!("Example: {} 1.1 (Year 2025, Day 1, Part 1)", args[0]);
        std::process::exit(1);
    }

    let project: &str = args[1].as_str();

    match project {
        "25.1.1" => y25::d01::part1::main(),
        "25.1.2" => y25::d01::part2::main(),
        "25.2.1" => y25::d02::part1::main(),
        "25.2.2" => y25::d02::part2::main(),
        "25.3.1" => y25::d03::part1::main(),
        "25.3.2" => y25::d03::part2::main(),
        "25.4.1" => y25::d04::part1::main(),
        "25.4.2" => y25::d04::part2::main(),
        "25.5.1" => y25::d05::part1::main(),
        "25.5.2" => y25::d05::part2::main(),
        "25.6.1" => y25::d06::part1::main(),
        "25.6.2" => y25::d06::part2::main(),
        "25.7.1" => y25::d07::part1::main(),
        "25.7.2" => y25::d07::part2::main(Calculation::Efficient),
        "25.8.1" => y25::d08::part1::main(),
        "25.8.2" => y25::d08::part2::main(),
        "25.9.1" => y25::d09::part1::main(),
        "25.9.2" => y25::d09::part2::main(),
        "25.10.1" => y25::d10::part1::main(),
        "25.10.2" => y25::d10::part2::main(),
        "25.11.1" => y25::d11::part1::main(),
        "25.11.2" => y25::d11::part2::main(),
        "25.12.1" => y25::d12::part1::main(),
        "25.12.2" => y25::d12::part2::main(),

        "1" => y25::d01::part2::main(),

        "25.7.2.1" => y25::d07::part2::main(Calculation::Efficient),
        "25.7.2.2" => y25::d07::part2::main(Calculation::Recursive),

        _ => eprintln!("<Year (Last 2 Digits)>.<Day>.<Part> -> seperated by a point"),
    }
}
