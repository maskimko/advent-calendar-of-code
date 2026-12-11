use clap::Parser;
use log::error;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::exit;

#[derive(Parser, Debug)]
#[command(
    version,
    about = "Day 8 of advent of code 2026",
    long_about = "Day 8 of advent of code 2026 URL: https://adventofcode.com/2026/day/8"
)]
struct Args {
    #[arg(help = "file to read input from")]
    input_file: String,
}

#[derive(Debug)]
struct InputData {
    seed: String,
    password_start: u32,
    password_length: usize,
}

fn parse_input(file: &str) -> Result<InputData, Box<dyn Error>> {
    let input_file = File::open(file)?;
    let lines = BufReader::new(input_file).lines();
    let mut seed = None;
    let mut pwd_start = None;
    let mut pwd_len = None;
    for line in lines {
        match line {
            Ok(l) if l.starts_with("Seed:") => {
                seed = l.split_once(":").map(|(_, s)| s.trim().to_owned());
            }
            Ok(l) if l.starts_with("Password start:") => {
                pwd_start = l
                    .split_once(":")
                    .map(|(_, s)| s.trim())
                    .and_then(|s| s.parse::<u32>().ok());
            }
            Ok(l) if l.starts_with("Password length:") => {
                pwd_len = l
                    .split_once(":")
                    .and_then(|(_, s)| s.trim().parse::<usize>().ok());
            }
            Ok(input) => {
                error!("unexpected input '{}'", input);
                exit(1);
            }
            Err(e) => {
                error!("Error reading line '{}'", e);
                exit(1);
            }
        }
    }
    Ok(InputData {
        seed: seed.expect("seed should have been read").to_owned(),
        password_start: pwd_start.expect("password start should have been read"),
        password_length: pwd_len.expect("password length should have been read"),
    })
}
fn main() {
    env_logger::init();
    let args = Args::parse();
    let input = match parse_input(&args.input_file) {
        Ok(data) => data,
        Err(e) => {
            error!("{}", e);
            exit(3);
        }
    };

    println!("Input: {:?}", input);
}
