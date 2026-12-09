use log::{debug, error};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Day 6 of advent calendar of code 2026",
    long_about = "Day 6 of advent calendar of code 2026. URL: https://adventofcode.com/2026/day/6"
)]
struct Args {
    #[arg(help = "")]
    file: String,

    #[arg(long, help = "solve for part 2")]
    part2: bool,
}
type Link = (u32, Vec<u32>);
fn parse_link(link: &str) -> Option<Link> {
    let mut link_chunk_iter = link.split("-");
    let fs = link_chunk_iter.next()?;
    let tos = link_chunk_iter.next()?;
    if !link_chunk_iter.next().is_none() {
        error!("failed to parse the link. Format should be 'x-y,z,...' where x, y and z are non-negative integers");
        return None;
    }
    let from: u32 = fs.parse::<u32>().ok()?;
    let directions: Vec<u32> = tos
        .split(",")
        .map(|d| d.parse::<u32>())
        .collect::<Result<_, _>>()
        .ok()?;
    Some((from, directions))
}

fn parse_input(file: &str) -> Result<HashMap<u32, Vec<u32>>, Box<dyn Error>> {
    let input = File::open(file)?;
    let links: Vec<String> = BufReader::new(input).lines().collect::<Result<_, _>>()?;
    links
        .into_iter()
        .map(|l| parse_link(&l).ok_or_else(|| format!("failed to parse link '{}'", l).into()))
        .collect::<Result<HashMap<_, _>, _>>()
}

fn normalize(input: HashMap<u32, Vec<u32>>) -> HashMap<u32, Vec<u32>> {
    // adds bidirectional links to the hash map graph representation
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();
    input.iter().for_each(|(k, v)| {
        v.iter().for_each(|n| {
            let forward = graph.entry(*k).or_insert(vec![]);
            forward.push(*n);
            let reverse = graph.entry(*n).or_insert(vec![]);
            reverse.push(*k);
        });
    });
    graph
}
fn peal(normalized_graph: &HashMap<u32, Vec<u32>>) -> HashMap<u32, Vec<u32>> {
    // remove outer edge ( the one whic does not have all four links)
    let mut pealed = normalized_graph.clone();
    let outers = normalized_graph
        .iter()
        .filter(|(_, v)| v.len() < 4)
        .map(|(k, _)| *k)
        .collect::<Vec<u32>>();
    let outers_connections: HashSet<u32> = outers
        .iter()
        .filter_map(|g| normalized_graph.get(g))
        .flatten()
        .cloned()
        .collect();
    // remove outer layer
    outers.iter().for_each(|o| {
        pealed.remove(o);
    });
    // prune links to
    outers_connections.iter().for_each(|o| {
        if let Some(entry) = pealed.get(o) {
            let pruned: Vec<u32> = entry
                .iter()
                .filter(|j| !outers.contains(j))
                .cloned()
                .collect();
            pealed.insert(*o, pruned);
        }
    });
    pealed
}
fn get_central_value(normalized: &HashMap<u32, Vec<u32>>) -> Option<u32> {
    let mut pealed = normalized.clone();
    while pealed.len() > 1 {
        pealed = peal(&pealed);
    }
    if pealed.len() != 1 {
        error!("something went wrong. Pealed graph should have exactly 1 element, if the grid is square");
        return None;
    }
    pealed.keys().next().cloned()
}
#[derive(Debug, Eq, PartialEq, Clone)]
enum Orientation {
    // Clockwise, starts with north
    // which means that first next element in the outer grid will be placed on top of the inner
    // grid
    North,
    East,
    South,
    West,
}
fn make_grid(size: usize) -> Vec<Vec<u32>> {
    let mut grid: Vec<Vec<u32>> = Vec::with_capacity(size);
    for i in 0..size {
        grid[i] = Vec::with_capacity(size);
    }
    grid
}
fn wrap_grid(inner: Vec<Vec<u32>>) -> Vec<Vec<u32>> {
    let mut grid = make_grid(inner.len() + 2);
    for i in 1..(grid.len() - 1) {
        for j in 1..(grid.len() - 1) {
            grid[i][j] = inner[i - 1][j - 1]
        }
    }
    grid
}
fn get_first_to_surround_from_outer(outer: &Vec<Vec<u32>>, orient: Orientation) -> u32 {
    match orient {
        Orientation::North => {
            let y = 1;
            let x = (outer.len() - 1) / 2;
            outer[y][x]
        }
        Orientation::East => {
            let x = outer.len() - 2;
            let y = (outer.len() - 1) / 2;
            outer[y][x]
        }
        Orientation::South => {
            let y = outer.len() - 2;
            let x = (outer.len() - 1) / 2;
            outer[y][x]
        }
        Orientation::West => {
            let x = 1;
            let y = (outer.len() - 1) / 2;
            outer[y][x]
        }
    }
}
fn get_first_to_surround(inner: Vec<Vec<u32>>, orient: Orientation) -> u32 {
    match orient {
        Orientation::North => {
            let y = 0;
            let x = (inner.len() - 1) / 2;
            inner[y][x]
        }
        Orientation::East => {
            let x = inner.len() - 1;
            let y = (inner.len() - 1) / 2;
            inner[y][x]
        }
        Orientation::South => {
            let y = inner.len() - 1;
            let x = (inner.len() - 1) / 2;
            inner[y][x]
        }
        Orientation::West => {
            let x = 0;
            let y = (inner.len() - 1) / 2;
            inner[y][x]
        }
    }
}
fn get_first_surround_coordinate(size: usize, orient: Orientation) -> (usize, usize) {
    match orient {
        Orientation::North => (0, size - 1 / 2),
        Orientation::East => (size - 1 / 2, size - 1),
        Orientation::South => (size - 1, size - 1 / 2),
        Orientation::West => (size - 1 / 2, 0),
    }
}
fn get_next_surround_coordinate(size: usize, x: usize, y: usize) -> (usize, usize) {
    //Clockwise (y, x)
    if y == 0 {
        if x == size - 1 {
            //turn down
            (y + 1, x)
        } else {
            (y, x + 1)
        }
    } else if x == size - 1 {
        if y == size - 1 {
            //turn left
            (y, x - 1)
        } else {
            (y + 1, x)
        }
    } else if y == size - 1 {
        if x == 0 {
            //turn up
            (y - 1, x)
        } else {
            (y, x - 1)
        }
    } else if x == 0 {
        if y == 0 {
            //turn left
            (y, x + 1)
        } else {
            (y - 1, x)
        }
    } else {
        panic!(
            "provided coordinates [y{}:x{}]are not from outer border",
            y, x
        );
    }
}

fn get_surround_coordinates(size: usize, orient: Orientation) -> Vec<(usize, usize)> {
    let mut surrounds = vec![get_first_surround_coordinate(size, orient)];
    let (init_y, init_x) = surrounds[0];
    let (x, y) = (init_y, init_x);
    loop {
        let (y, x) = get_next_surround_coordinate(size, x, y);
        surrounds.push((y, x));
        if y == init_y && x == init_x {
            break;
        }
    }
    surrounds
}

fn is_corner(x: usize, y: usize, size: usize) -> bool {
    if x == 0 && y == 0 {
        return true;
    }
    if x == 0 && y == size - 1 {
        return true;
    }
    if y == 0 && x == size - 1 {
        return true;
    }
    if y == size - 1 && x == size - 1 {
        return true;
    }
    false
}

fn get_inner_neighbor(x: usize, y: usize, size: usize) -> Option<(usize, usize)> {
    if is_corner(x, y, size) {
        return None;
    }
    if x == 0 {
        return Some((y, x + 1));
    }
    if y == 0 {
        return Some((y + 1, x));
    }
    if x == size - 1 {
        return Some((y, x - 1));
    }
    if y == size - 1 {
        return Some((y - 1, x));
    }
    error!("coordinates [y{}:x{}] does not belong to the border", y, x);
    None
}

fn fill_in_surround(
    grid: &mut Vec<Vec<u32>>,
    surrounds: Vec<u32>,
    graph: &HashMap<u32, Vec<u32>>,
    orient: Orientation,
) {
    let surround_coordinates = get_surround_coordinates(grid.len(), orient.clone());
    let first_from_inner = get_first_to_surround_from_outer(grid, orient.clone());
    let mut pv = surrounds
        .iter()
        .filter_map(|s| graph.get(s).map(|v| (s, v)))
        .filter(|(_, v)| v.contains(&first_from_inner))
        .map(|(s, _)| s)
        .cloned()
        .next()
        .unwrap();
    //Probably optimize with removals

    let (py, px) = surround_coordinates[0];
    grid[py][px] = pv;
    for i in 1..surround_coordinates.len() {
        let (ny, nx) = surround_coordinates[i];
        let (iy, ix) = get_inner_neighbor(nx, ny, grid.len()).expect("should be inner coordinate");
        let previous_connections = graph.get(&pv).expect("previous should have connections");
        if is_corner(ny, nx, grid.len()) {
            let nv = surrounds
                .iter()
                .filter(|s| graph.get(s).filter(|v| v.contains(&pv)).is_some())
                .cloned()
                .next()
                .expect("corner should have adjacent connection to the previous element");
            grid[ny][nx] = nv;
            pv = nv;
        } else {
            let inner_value = grid[iy][ix];
            let inner_connections = graph
                .get(&inner_value)
                .expect("inner should have connections");
            let nv = previous_connections
                .iter()
                .filter(|p| inner_connections.contains(p))
                .cloned()
                .next()
                .expect("should have 1 element in intersection");
            grid[ny][nx] = nv;
            pv = nv;
        }
    }
}

fn process_grid_layer(
    graph: &HashMap<u32, Vec<u32>>,
    depth: u32,
    orient: Orientation,
) -> Vec<Vec<u32>> {
    if graph.len() == 1 {
        let central = graph
            .keys()
            .next()
            .cloned()
            .expect("the central value must exist");
        return vec![vec![central]];
    }
    debug!("pealing depth: {}", depth);
    let pealed = peal(graph);
    let inner_grid = process_grid_layer(&pealed, depth + 1, orient.clone());
    let mut grid = wrap_grid(inner_grid);
    let surrounds = graph
        .keys()
        .filter(|k| !pealed.contains_key(k))
        .cloned()
        .collect::<Vec<u32>>();
    fill_in_surround(&mut grid, surrounds, graph, orient);

    grid
}
fn build_grid(normalized: &HashMap<u32, Vec<u32>>) -> Vec<Vec<u32>> {
    process_grid_layer(normalized, 0, Orientation::North)
}

fn get_print_value_length(grid: &[Vec<u32>]) -> usize {
    grid.iter()
        .map(|r| r.iter().map(|v| v.to_string().len()).max().unwrap())
        .max()
        .unwrap()
}

fn print_grid(grid: &[Vec<u32>]) {
    let max_value_len = get_print_value_length(grid);
    for (n, row) in grid.iter().enumerate() {
        let line: String = row
            .iter()
            .map(|v| format!("{:^max_value_len$}", v))
            .collect::<Vec<_>>()
            .join(" - ");
        let connections = (0..row.len())
            .map(|_| format!("{:^max_value_len$}", "|"))
            .collect::<Vec<_>>()
            .join("   ");
        println!("{}", line);
        if n != grid.len() - 1 {
            println!("{}", connections);
        }
    }
}

fn main() {
    let args = Args::parse();
    match parse_input(&args.file) {
        Ok(input) => {
            println!("Normalized graph");
            let normalized = normalize(input);
            normalized
                .iter()
                .for_each(|(k, v)| println!("{}: {:?}", k, v));
            if !args.part2 {
                let result = get_central_value(&normalized);
                match result {
                    Some(s) => println!("Solution: {}", s),
                    None => println!("Have not found any solutions"),
                }
            } else {
                let grid = build_grid(&normalized);
                print_grid(&grid);
            }
        }
        Err(e) => {
            error!("failed to parse input. Error: {}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{normalize, parse_input, peal};

    #[test]
    fn test_input_e2e() {
        let input = parse_input("../test_input.txt");
        assert!(input.is_ok());
        let input = input.unwrap();
        let normalized = normalize(input);
        let pealed = peal(&normalized);
        assert_eq!(pealed.len(), 1);
        let central = pealed.keys().next();
        assert!(central.is_some());
        let central = central.unwrap();
        assert_eq!(*central, 6);
        assert!(pealed.get(central).unwrap().is_empty());
    }
}
