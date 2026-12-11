use clap::Parser;
use core::fmt;
use log::{debug, error, info};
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

#[derive(Debug, Eq, PartialEq, Clone, Ord, PartialOrd, Hash)]
enum Instruction {
    At(String, i32, i32),
    From(String, i32, i32, String),
    Between(String, String, String),
    ExtrapolateFrom(String, String, String),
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
            Instruction::ExtrapolateFrom(id, one, another) => {
                write!(f, "{} can be extrapolated from {} and {}", id, one, another)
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
            Instruction::ExtrapolateFrom(id, _, _) => id.as_str(),
        }
    }
}

fn debug_indented(msg: &str, depth: usize) {
    let indent = if depth < 20 {
        format!("{:>depth$}", " ", depth = depth)
    } else {
        let slow_indent = 20 + ((depth - 20) / 10);
        format!(
            "{:^sl$}",
            format!("[indentation: {}]", depth),
            sl = slow_indent
        )
    };
    debug!("{}{}", indent, msg);
}
fn info_indented(msg: &str, depth: usize) {
    let indent = if depth < 20 {
        format!("{:>depth$}", " ", depth = depth)
    } else {
        let slow_indent = 20 + ((depth - 20) / 10);
        format!(
            "{:^sl$}",
            format!("[indentation: {}]", depth),
            sl = slow_indent
        )
    };
    info!("{}{}", indent, msg);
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
    Err("line does not much any known pattern".into())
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

//TODO: Make reverse from and extrapolation conditional
fn build_graph(instructions: &[Instruction]) -> HashMap<String, Vec<Instruction>> {
    let mut mapping: HashMap<String, Vec<Instruction>> = HashMap::new();
    instructions.iter().for_each(|i| {
        let entry = mapping.entry(i.id().to_string()).or_insert(vec![]);
        entry.push(i.clone());
        entry.sort();
        if let Instruction::From(tid, dx, dy, fid) = i {
            let fentry = mapping.entry(fid.to_string()).or_insert(vec![]);
            fentry.push(Instruction::From(
                fid.to_string(),
                -dx,
                -dy,
                tid.to_string(),
            ));
            fentry.sort();
        }
        if let Instruction::Between(bid, one, another) = i {
            let extra1 =
                Instruction::ExtrapolateFrom(one.to_string(), bid.to_string(), another.to_string());
            let extra2 =
                Instruction::ExtrapolateFrom(another.to_string(), bid.to_string(), one.to_string());
            [extra1, extra2].into_iter().for_each(|e| {
                let fentry = mapping.entry(e.id().to_string()).or_insert(vec![]);
                fentry.push(e);
                fentry.sort();
            });
        }
    });
    mapping
}


fn resolve_all_graph(graph: HashMap<String, Vec<Instruction>>) -> HashMap<String,Coordinate> {
    let mut known_mapping : HashMap<String, Coordinate>= HashMap::new(); 
    let mut left_to_be_resolved : Vec<Instruction> = graph.into_values().flatten().collect::<HashSet<Instruction>>().into_iter().collect();
    let mut round = 0;
    loop {
        round +=1 ;
    let mut yet_unresolved = vec![];
    for instruction in left_to_be_resolved.iter(){
        if known_mapping.contains_key(instruction.id()) {
            continue;
        }
        match instruction {
           Instruction::At(id, x, y) => {
               known_mapping.insert(id.to_string(), (*x,*y));
           },
           Instruction::From(to, dx, dy, from) => {
               if let Some((fx,fy)) = known_mapping.get(from) {
                   known_mapping.insert(to.to_string(), (dx+fx, dy+fy)); 
               } else {
                   yet_unresolved.push(instruction.clone());
               }
           },
           Instruction::Between(bid, a, b) => {
                if let Some((ax,ay)) = known_mapping.get(a) && let Some((bx,by)) = known_mapping.get(b) {
                        known_mapping.insert(bid.to_string(), ((ax + bx) / 2, (ay + by) / 2));
                } else {
                    yet_unresolved.push(instruction.clone());
                }
           },
           Instruction::ExtrapolateFrom(eid, c, b) => {

                if let Some((cx,cy)) = known_mapping.get(c) && let Some((bx,by)) = known_mapping.get(b) {
                         known_mapping.insert(eid.to_string(),((2 * cx - bx), (2 * cy - by)));
                } else {
                    yet_unresolved.push(instruction.clone());
                }
           }
        }
    }
    debug!("after round {} resolved {}(+{}) instructions, and left {} ones", round, known_mapping.len(), left_to_be_resolved.len() - yet_unresolved.len(), yet_unresolved.len());
    if yet_unresolved.len() == left_to_be_resolved.len() {
        info!("no progress have been made on round {}. There is still {} unresolved instructions", round, yet_unresolved.len());
        break;
    }
    left_to_be_resolved = yet_unresolved;
    }

    known_mapping
}
fn resolve_all_instructions( instructions : Vec<Instruction>) -> HashMap<String,Coordinate> {
    let mut known_mapping : HashMap<String, Coordinate>= HashMap::new(); 
    let mut left_to_be_resolved = instructions.clone();
    let mut round = 0;
    loop {
        round +=1 ;
    let mut yet_unresolved = vec![];
    for instruction in left_to_be_resolved.iter(){
        if known_mapping.contains_key(instruction.id()) {
            continue;
        }
        match instruction {
           Instruction::At(id, x, y) => {
               known_mapping.insert(id.to_string(), (*x,*y));
           },
           Instruction::From(to, dx, dy, from) => {
               if let Some((fx,fy)) = known_mapping.get(from) {
                   known_mapping.insert(to.to_string(), (dx+fx, dy+fy)); 
               } else {
                   yet_unresolved.push(instruction.clone());
               }
           },
           Instruction::Between(bid, a, b) => {
                if let Some((ax,ay)) = known_mapping.get(a) && let Some((bx,by)) = known_mapping.get(b) {
                        known_mapping.insert(bid.to_string(), ((ax + bx) / 2, (ay + by) / 2));
                } else {
                    yet_unresolved.push(instruction.clone());
                }
           },
           Instruction::ExtrapolateFrom(eid, c, b) => {

                if let Some((cx,cy)) = known_mapping.get(c) && let Some((bx,by)) = known_mapping.get(b) {
                         known_mapping.insert(eid.to_string(),((2 * cx - bx), (2 * cy - by)));
                } else {
                    yet_unresolved.push(instruction.clone());
                }
           }
        }
    }
    debug!("after round {} resolved {}(+{}) instructions, and left {} ones", round, known_mapping.len(), left_to_be_resolved.len() - yet_unresolved.len(), yet_unresolved.len());
    if yet_unresolved.len() == left_to_be_resolved.len() {
        info!("no progress have been made on round {}. There is still {} unresolved instructions", round, yet_unresolved.len());
        break;
    }
    left_to_be_resolved = yet_unresolved;
    }

    known_mapping
}

fn search_node_step(
    id: &str,
    graph: &HashMap<String, Vec<Instruction>>,
    depth: u32,
    path: &mut Vec<String>,
    resolved: &mut HashMap<String, Coordinate>,
    seen: &mut HashMap<String, HashSet<Instruction>>,
) -> Option<Coordinate> {
    debug_indented(format!("inspecting node '{}'", id).as_str(), depth as usize);
    let instructions = graph.get(id)?;
    for instruction in instructions {
        if let Some(coord) = resolved.get(id) {
            debug_indented(
                format!("quick result for node '{}'", id).as_str(),
                depth as usize,
            );
            return Some(*coord);
        }

        if seen.get(id).and_then(|h| h.get(instruction)).is_some() {
            // if the result was cached, it should have been returned a couple of lines above
            return None;
        }
        (*seen.entry(id.to_string()).or_default()).insert(instruction.clone());
        match instruction {
            Instruction::At(known, x, y) => {
                resolved.insert(known.to_string(), (*x, *y));
                info_indented(format!("got result node '{}'", id).as_str(), depth as usize);
                return Some((*x, *y));
            }
            Instruction::From(to, dx, dy, from) => {
                if let Some(known) = resolved.get(to) {
                    debug_indented(format!("got cached node '{}'", id).as_str(), depth as usize);
                    return Some(*known);
                }
                if !path.contains(to) {
                    path.push(id.to_string());
                    let result = search_node_step(from, graph, depth + 1, path, resolved, seen);
                    path.pop();

                    if let Some((from_x, from_y)) = result {
                        let coord = (from_x + dx, from_y + dy);
                        resolved.insert(to.to_string(), coord);
                        info_indented(format!("got result node '{}'", id).as_str(), depth as usize);
                        return Some(coord);
                    }
                }
            }
            Instruction::Between(bid, a, b) => {
                if let Some(coord) = resolved.get(bid) {
                    debug_indented(format!("got cached node '{}'", id).as_str(), depth as usize);
                    return Some(*coord);
                }
                if !path.contains(bid) {
                    path.push(id.to_string());
                    let coord_a = search_node_step(a, graph, depth + 1, path, resolved, seen);
                    let coord_b = search_node_step(b, graph, depth + 1, path, resolved, seen);
                    path.pop();
                    if let Some((a_x, a_y)) = coord_a
                        && let Some((b_x, b_y)) = coord_b
                    {
                        info_indented(format!("got result node '{}'", id).as_str(), depth as usize);
                        return Some(((a_x + b_x) / 2, (a_y + b_y) / 2));
                    }
                }
            }
            Instruction::ExtrapolateFrom(eid, c, b) => {
                if let Some(coord) = resolved.get(eid) {
                    debug_indented(format!("got cached node '{}'", id).as_str(), depth as usize);
                    return Some(*coord);
                }
                if !path.contains(eid) {
                    path.push(id.to_string());
                    let coord_c = search_node_step(c, graph, depth + 1, path, resolved, seen);
                    let coord_b = search_node_step(b, graph, depth + 1, path, resolved, seen);
                    path.pop();
                    if let Some((c_x, c_y)) = coord_c
                        && let Some((b_x, b_y)) = coord_b
                    {
                        info_indented(format!("got result node '{}'", id).as_str(), depth as usize);
                        let coord = ((2 * c_x - b_x), (2 * c_y - b_y));
                        resolved.insert(eid.to_string(), coord);
                        return Some(coord);
                    }
                }
            }
        };
    }
    None
}
fn search_node(id: &str, graph: &HashMap<String, Vec<Instruction>>) -> Option<Coordinate> {
    let mut resolved: HashMap<String, Coordinate> = HashMap::new();
    let mut path = vec![];
    let mut seen_instructions_for_id: HashMap<String, HashSet<Instruction>> = HashMap::new();
    search_node_step(
        id,
        graph,
        1,
        &mut path,
        &mut resolved,
        &mut seen_instructions_for_id,
    )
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
        let known = resolve_all_graph(graph);
        match known.get("X"){
            Some((x, y)) => println!("Found! It is on [{},{}]", x, y),
            None => println!("Failed to found X"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Coordinate, Instruction, build_graph, parse_input, parse_input_line, search_node};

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
