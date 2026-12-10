use clap::Parser;
use core::fmt;
use log::error;
use regex::Regex;
use std::collections::HashMap;
use std::process::exit;
use std::sync::LazyLock;
use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Parser, Debug)]
#[command(
    version,
    about = "Day 7 of advent calendar 2026",
    long_about = "Day 7 of advent calendar 2026 URL: https://adventofcode.com/2026/day/7"
)]
struct Args {
    #[arg(help = "file to read input from")]
    input_file: String,
    #[arg(short, long, help = "print more information")]
    verbose: bool,
}

type Coordinate = (i32, i32);

#[derive(Debug, Eq, PartialEq, Clone)]
enum Instruction {
    At(String, i32, i32),
    From(String, i32, i32, String),
    Between(String, String, String),
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::At(id, x, y) => write!(f, "{} is at {},{}", id, x, y),
            Instruction::From(id, dx, dy, from) => {
                write!(f, "{} is {},{} from {}", id, dx, dy, from)
            }
            Instruction::Between(id, one, another) => {
                write!(f, "{} is between {} and {}", id, one, another)
            }
        }
    }
}

impl From<Instruction> for String {
    fn from(value: Instruction) -> Self {
        format!("{}", value)
    }
}

impl Instruction {
    fn id(&self) -> &str {
        match self {
            Instruction::At(id, _, _) => id.as_str(),
            Instruction::From(id, _, _, _) => id.as_str(),
            Instruction::Between(id, _, _) => id.as_str(),
        }
    }
}

fn parse_input_line(line: &str) -> Result<Instruction, Box<dyn Error>> {
    static AT_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?P<ID>[A-Z]+) is at (?P<X>[0-9]+),(?P<Y>[0-9]+)").unwrap());
    static FROM_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?P<ID>[A-Z]+) is (?P<DX>[+-]?[0-9]+),(?P<DY>[-+]?[0-9]+) from (?P<FROM>[A-Z]+)",
        )
        .unwrap()
    });
    static BETWEEN_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?P<ID>[A-Z]+) is between (?P<ONE>[A-Z]+) and (?P<ANOTHER>[A-Z]+)").unwrap()
    });
    if let Some(captures) = AT_RE.captures(line) {
        let id: String = captures
            .name("ID")
            .map(|m| m.as_str().to_string())
            .ok_or::<String>("failed to get id from 'at' instruction".into())?;
        let coord_x: i32 = captures
            .name("X")
            .map(|m| m.as_str().to_string())
            .ok_or::<String>("failed to get x coordinate from 'at' instruction".into())
            .and_then(|x| x.parse::<i32>().map_err(|e| e.to_string()))?;
        let coord_y: i32 = captures
            .name("Y")
            .map(|m| m.as_str().to_string())
            .ok_or("failed to get y coordinate from 'at' instruction".into())
            .and_then(|x| x.parse::<i32>().map_err(|e| e.to_string()))?;
        return Ok(Instruction::At(id, coord_x, coord_y));
    }
    if let Some(captures) = FROM_RE.captures(line) {
        let id: String = captures
            .name("ID")
            .map(|m| m.as_str().to_string())
            .ok_or::<String>("failed to get id from 'at' instruction".into())?;
        let coord_dx: i32 = captures
            .name("DX")
            .map(|m| m.as_str().parse::<i32>().map_err(|e| e.to_string()))
            .ok_or("failed to get dx coordinate from 'from' instruction".into())
            .flatten()?;
        let coord_dy: i32 = captures
            .name("DY")
            .map(|m| m.as_str().to_string())
            .ok_or("failed to get dy coordinate from 'from' instruction".into())
            .and_then(|x| x.parse::<i32>().map_err(|e| e.to_string()))?;
        let from: String = captures
            .name("FROM")
            .map(|m| m.as_str().to_string())
            .ok_or::<String>("failed to get 'from' from 'from' instruction".into())?; // The best error message ever :D
        return Ok(Instruction::From(id, coord_dx, coord_dy, from));
    }
    if let Some(captures) = BETWEEN_RE.captures(line) {
        let id: String = captures
            .name("ID")
            .map(|m| m.as_str().to_string())
            .ok_or::<String>("failed to get id from 'at' instruction".into())?;
        let one: String = captures
            .name("ONE")
            .map(|m| m.as_str().to_string())
            .ok_or::<String>("failed to get 'one' from 'between' instruction".into())?;
        let another: String = captures
            .name("ANOTHER")
            .map(|m| m.as_str().to_string())
            .ok_or::<String>("failed to get 'another' from 'between' instruction".into())?;
        return Ok(Instruction::Between(id, one, another));
    }
    return Err("line does not much any known pattern".into());
}

fn parse_input(file: &str) -> Result<Vec<Instruction>, Box<dyn Error>> {
    let input_file = File::open(file)?;
    let instructions: Vec<Instruction> = BufReader::new(input_file)
        .lines()
        .map(|r| {
            r.map_err(|e| e.into())
                .and_then(|l| parse_input_line(l.as_str()))
        })
        .collect::<Result<Vec<Instruction>, _>>()?;
    Ok(instructions)
}

fn build_graph(instructions: &[Instruction]) -> HashMap<String, Instruction> {
    instructions
        .iter()
        .map(|i| (i.id().to_string(), i.clone()))
        .collect()
}

fn search_node(id: &str, graph: &HashMap<String, Instruction>) -> Option<Coordinate> {
    graph.get(id).and_then(|instruction| match instruction {
        Instruction::At(_, x, y) => Some((*x, *y)),
        Instruction::From(_, dx, dy, from) => {
            search_node(from, graph).map(|(from_x, from_y)| (from_x + dx, from_y + dy))
        }
        Instruction::Between(_, a, b) => {
            let (a_x, a_y) = search_node(a, graph)?;
            let (b_x, b_y) = search_node(b, graph)?;
            Some(((a_x + b_x) / 2, (a_y + b_y) / 2))
        }
    })
}

fn main() {
    env_logger::init();

    let args = Args::parse();
    let instructions = match parse_input(&args.input_file) {
        Ok(i) => i,
        Err(e) => {
            error!(
                "failed to parse intructions file {}. Error: {}",
                args.input_file, e
            );
            exit(2);
        }
    };
    if args.verbose {
        instructions.iter().for_each(|i| println!("{}", i));
    }
    let graph = build_graph(&instructions);
    match search_node("SHOVEL", &graph) {
        Some((x, y)) => println!("Found! It is on [{},{}]", x, y),
        None => println!("Failed to found SHOVEL"),
    }
}

#[cfg(test)]
mod tests {
    use crate::{build_graph, parse_input, parse_input_line, search_node, Coordinate, Instruction};

    #[test]
    fn test_parse_test_input() {
        let instructions = parse_input("../test_input.txt");
        assert!(instructions.is_ok());
        let instructions = instructions.unwrap();
        assert_eq!(instructions.len(), 8);
    }

    #[test]
    fn test_search_node_test_input() {
        let instructions = parse_input("../test_input.txt").unwrap();
        assert_eq!(instructions.len(), 8);
        let graph = build_graph(&instructions);
        let coords: Option<Coordinate> = search_node("SHOVEL", &graph);
        assert!(coords.is_some());
        let (x, y) = coords.unwrap();
        assert_eq!(x, 10185);
        assert_eq!(y, 13797);
    }

    #[test]
    fn test_parse_input_line_at() {
        let at = "A is at 10606,13707";
        let instruction = parse_input_line(at);
        assert!(instruction.is_ok());
        let instruction = instruction.unwrap();
        assert_eq!(Instruction::At("A".to_string(), 10606, 13707), instruction);
    }
    #[test]
    fn test_parse_input_line_between() {
        let between = "D is between E and B";
        let instruction = parse_input_line(between);
        assert!(instruction.is_ok());
        let instruction = instruction.unwrap();
        assert_eq!(
            Instruction::Between("D".to_string(), "E".to_string(), "B".to_string()),
            instruction
        );
    }
    #[test]
    fn test_parse_input_line_from() {
        let from_h = "G is +0,-0 from H";
        let from_a = "B is +17,-161 from A";
        let instruction = parse_input_line(from_h);
        assert!(instruction.is_ok());
        let instruction = instruction.unwrap();
        assert_eq!(
            Instruction::From("G".to_string(), 0, 0, "H".to_string()),
            instruction
        );
        let instruction = parse_input_line(from_a).unwrap();
        assert_eq!(
            Instruction::From("B".to_string(), 17, -161, "A".to_string()),
            instruction
        );
    }
}
