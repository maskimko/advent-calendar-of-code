use clap::Parser;
use core::fmt;
use log::{debug, error};
use regex::Regex;
use std::collections::{HashMap, HashSet};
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
    #[arg(long, help = "solve for part 2")]
    part2: bool,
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

fn build_graph(instructions: &[Instruction]) -> HashMap<String, Vec<Instruction>> {
    let mut mapping: HashMap<String, Vec<Instruction>> = HashMap::new();
    instructions.iter().for_each(|i| {
        let entry = mapping.entry(i.id().to_string()).or_insert(vec![]);
        entry.push(i.clone());
        if let Instruction::From(tid, dx, dy, fid) = i {
            let fentry = mapping.entry(fid.to_string()).or_insert(vec![]);
            fentry.push(Instruction::From(
                fid.to_string(),
                -dx,
                -dy,
                tid.to_string(),
            ));
        }
    });
    mapping
}

fn reverse_from_instructions(graph: HashMap<String, Instruction>) -> HashMap<String, Instruction> {
    graph
        .iter()
        .flat_map(|(id, instruction)| match instruction {
            Instruction::From(to, dx, dy, from) => {
                if graph.contains_key(from) {
                    vec![(id.clone(), instruction.clone())]
                } else {
                    vec![
                        (id.clone(), instruction.clone()),
                        (
                            from.clone(),
                            Instruction::From(from.clone(), -dx, -dy, to.clone()),
                        ),
                    ]
                }
            }
            _ => vec![(id.clone(), instruction.clone())],
        })
        .collect()
}

fn search_node_step(
    id: &str,
    graph: &HashMap<String, Vec<Instruction>>,
    depth: u32,
    seen: &mut HashSet<String>,
    resolved: &mut HashMap<String, Coordinate>,
) -> Option<Coordinate> {
    debug!("inspecting node '{}' (depth: {:04})", id, depth);
    graph
        .get(id)
        .and_then(|instructions| {
            instructions
                .iter()
                .map(|instruction| match instruction {
                    Instruction::At(known, x, y) => {
                        seen.insert(known.to_string());
                        resolved.insert(known.to_string(), (*x, *y));
                        Some((*x, *y))
                    }
                    Instruction::From(to, dx, dy, from) => {
                        let known = resolved.get(to);
                        if let Some(known_location) = known {
                            Some(*known_location)
                        } else {
                            if seen.contains(to) {
                                None
                            } else {
                                seen.insert(to.to_string());

                                let result =
                                    search_node_step(from, graph, depth + 1, seen, resolved);

                                if let Some((from_x, from_y)) = result {
                                    let coord = (from_x + dx, from_y + dy);
                                    resolved.insert(to.to_string(), coord);
                                    Some(coord)
                                } else {
                                    seen.insert(to.to_string());
                                    None
                                }
                            }
                        }
                    }
                    Instruction::Between(_, a, b) => {
                        let (a_x, a_y) = search_node_step(a, graph, depth + 1, seen, resolved)?;
                        let (b_x, b_y) = search_node_step(b, graph, depth + 1, seen, resolved)?;
                        Some(((a_x + b_x) / 2, (a_y + b_y) / 2))
                    }
                })
                .next()
        })
        .flatten()
}
fn search_node(id: &str, graph: &HashMap<String, Vec<Instruction>>) -> Option<Coordinate> {
    let mut resolved: LazyLock<HashMap<String, Coordinate>> = LazyLock::new(|| HashMap::new());
    let mut seen = HashSet::new();
    search_node_step(id, graph, 1, &mut seen, &mut resolved)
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
    println!("{:>22}:   {:6} instructions", "Got", instructions.len());
    let graph = build_graph(&instructions);
    println!("{:>22}: {:6} entries", "Graph", graph.len());

    if !args.part2 {
        match search_node("SHOVEL", &graph) {
            Some((x, y)) => println!("Found! It is on [{},{}]", x, y),
            None => println!("Failed to found SHOVEL"),
        }
    } else {
        match search_node("X", &graph) {
            Some((x, y)) => println!("Found! It is on [{},{}]", x, y),
            None => println!("Failed to found SHOVEL"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        build_graph, parse_input, parse_input_line, reverse_from_instructions, search_node,
        Coordinate, Instruction,
    };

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
    fn test_search_node_input() {
        let instructions = parse_input("../input.txt").unwrap();
        assert_eq!(instructions.len(), 813);
        let graph = build_graph(&instructions);
        let coords: Option<Coordinate> = search_node("SHOVEL", &graph);
        assert!(coords.is_some());
        let (x, y) = coords.unwrap();
        assert_eq!(x, 14500);
        assert_eq!(y, 16325);
    }

    #[test]
    fn test_search_node_x_input() {
        let instructions = parse_input("../input.txt").unwrap();
        assert_eq!(instructions.len(), 813);

        let graph = build_graph(&instructions);
        let coords: Option<Coordinate> = search_node("X", &graph);
        assert!(coords.is_some());
        let (x, y) = coords.unwrap();
        assert_eq!(x, 14500);
        assert_eq!(y, 16325);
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
