use log::{debug, error, info, warn};
use std::array::IntoIter;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::exit;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Day 6 of advent calendar of code 2026",
    long_about = "Day 6 of advent calendar of code 2026. URL: https://adventofcode.com/2026/day/6"
)]
struct Args {
    #[arg(help = "")]
    input_file: String,

    #[arg(short, long, help = "output graphs as map")]
    vebose: bool,
    #[arg(long, help = "solve for part 2")]
    part2: bool,

    #[arg(long, short, help = "direction of the grid")]
    orientation: Option<Orientation>,
    #[arg(long = "counterclockwise", help = "build counterclockwise")]
    spin: bool,

    #[arg(short, long, help = "read control coordinates from file")]
    control_coordinates_file: Option<String>,

    #[arg(short, long, help = "set position manually")]
    manual: bool,
}
const PLACEHOLDER_VALUE: u32 = 0;
type ControlCoordinate = ((usize, usize), u32);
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
fn parse_coordinates_input(file: &str) -> Result<Vec<ControlCoordinate>, Box<dyn Error>> {
    let input = File::open(file)?;
    let coordinates_data: Vec<String> = BufReader::new(input).lines().collect::<Result<_, _>>()?;
    let control_coordinates: Vec<ControlCoordinate> = coordinates_data
        .iter()
        .filter_map(|s| s.split_once(":"))
        .filter_map(|(s, coord)| s.parse::<u32>().ok().map(|id| (id, coord)))
        .filter_map(|(id, coord)| {
            coord
                .trim()
                .strip_prefix("[")
                .and_then(|s| s.strip_suffix("]"))
                .and_then(|s| s.trim().split_once(","))
                .and_then(|(sy, sx)| {
                    sy.parse()
                        .ok()
                        .and_then(|y| sx.parse().ok().map(|x| (y, x)))
                })
                .map(|(y, x)| ((y, x), id))
        })
        .collect::<Vec<ControlCoordinate>>();

    Ok(control_coordinates)
}
fn shift_coordinates_by_relative(
    control_coordinates: &[ControlCoordinate],
    relative_coordinate: ControlCoordinate,
) -> Vec<ControlCoordinate> {
    let ((ry, rx), rid) = relative_coordinate;
    let cc: ControlCoordinate = control_coordinates
        .iter()
        .find(|(_, id)| *id == rid)
        .cloned()
        .expect("cannot find control id in provided list");
    let ((cy, cx), _) = cc;
    let shift_y = cy - ry;
    let shift_x = cx - rx;
    control_coordinates
        .iter()
        .map(|((y, x), id)| ((y - shift_y, x - shift_x), *id))
        .collect::<Vec<_>>()
}

fn get_relative_distance(a: ControlCoordinate, b: ControlCoordinate) -> (i32, i32) {
    let ((ay, ax), _) = a;
    let ((by, bx), _) = b;
    ((ay as i32 - by as i32), (ax as i32 - bx as i32))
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
enum Spin {
    Clockwise,
    Counterclockwise,
}
impl Spin {
    fn all() -> IntoIter<Spin, 2> {
        [Spin::Clockwise, Spin::Counterclockwise].into_iter()
    }
}
impl From<String> for Spin {
    fn from(value: String) -> Self {
        match value.trim().to_lowercase().as_str() {
            "clockwise" => Spin::Clockwise,
            "counterclockwise" => Spin::Counterclockwise,
            "-" => Spin::Clockwise,
            "+" => Spin::Counterclockwise,
            s => {
                warn!(
                    "cannot get Spin from string '{}' Using default Clockwise",
                    s
                );
                Spin::Clockwise
            }
        }
    }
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
impl Orientation {
    fn all() -> IntoIter<Orientation, 4> {
        [
            Orientation::North,
            Orientation::East,
            Orientation::South,
            Orientation::West,
        ]
        .into_iter()
    }
}
impl From<String> for Orientation {
    fn from(value: String) -> Self {
        match value.trim().to_lowercase().as_str() {
            "north" => Orientation::North,
            "east" => Orientation::East,
            "south" => Orientation::South,
            "west" => Orientation::West,
            s => {
                warn!(
                    "cannot get orientation from string '{}' Using default North",
                    s
                );
                Orientation::North
            }
        }
    }
}
fn make_grid(size: usize) -> Vec<Vec<u32>> {
    let mut grid: Vec<Vec<u32>> = Vec::with_capacity(size);
    for _ in 0..size {
        grid.push(vec![PLACEHOLDER_VALUE; size]);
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
fn get_first_to_surround_from_outer(outer: &[Vec<u32>], orient: &Orientation) -> u32 {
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
fn get_first_surround_coordinate(size: usize, orient: &Orientation) -> (usize, usize) {
    match orient {
        Orientation::North => (0, (size - 1) / 2),
        Orientation::East => ((size - 1) / 2, (size - 1)),
        Orientation::South => ((size - 1), (size - 1) / 2),
        Orientation::West => ((size - 1) / 2, 0),
    }
}
fn get_next_surround_coordinate(size: usize, x: usize, y: usize, spin: &Spin) -> (usize, usize) {
    match spin {
        Spin::Clockwise => {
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
                    //turn right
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
        Spin::Counterclockwise => {
            //Counterclockwise (y, x)
            if y == 0 {
                if x == 0 {
                    //turn down
                    (y + 1, x)
                } else {
                    (y, x - 1)
                }
            } else if x == 0 {
                if y == size - 1 {
                    //turn right
                    (y, x + 1)
                } else {
                    (y + 1, x)
                }
            } else if y == size - 1 {
                if x == size - 1 {
                    //turn up
                    (y - 1, x)
                } else {
                    (y, x + 1)
                }
            } else if x == size - 1 {
                if y == 0 {
                    //turn left
                    (y, x - 1)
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
    }
}

fn get_surround_coordinates(size: usize, orient: &Orientation, spin: &Spin) -> Vec<(usize, usize)> {
    let mut surrounds = vec![get_first_surround_coordinate(size, orient)];
    let (init_y, init_x) = surrounds[0];
    let mut x = init_x;
    let mut y = init_y;
    loop {
        (y, x) = get_next_surround_coordinate(size, x, y, spin);
        if y == init_y && x == init_x {
            break;
        }
        surrounds.push((y, x));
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
    orient: &Orientation,
    spin: &Spin,
) {
    let surround_coordinates = get_surround_coordinates(grid.len(), orient, spin);
    let first_from_inner = get_first_to_surround_from_outer(grid, orient);
    let mut neighbors: Vec<u32> = surrounds
        .iter()
        .filter_map(|s| graph.get(s).map(|v| (s, v)))
        .filter(|(_, v)| v.contains(&first_from_inner))
        .map(|(s, _)| s)
        .cloned()
        .collect();
    neighbors.sort();
    let mut pv = neighbors[0];
    //Probably optimize with removals

    let mut seen: HashSet<u32> = HashSet::new();
    let (py, px) = surround_coordinates[0];
    grid[py][px] = pv;
    seen.insert(pv);
    for (ny, nx) in surround_coordinates.into_iter().skip(1) {
        let previous_connections = graph.get(&pv).expect("previous should have connections");
        if is_corner(ny, nx, grid.len()) {
            let mut neighbors: Vec<u32> = surrounds
                .iter()
                .filter(|s| graph.get(s).filter(|v| v.contains(&pv)).is_some())
                .filter(|g| !seen.contains(g))
                .cloned()
                .collect();
            neighbors.sort();
            let nv = neighbors[0];
            grid[ny][nx] = nv;
            seen.insert(nv);
            pv = nv;
        } else {
            let (iy, ix) =
                get_inner_neighbor(nx, ny, grid.len()).expect("should be inner coordinate");
            let inner_value = grid[iy][ix];
            let inner_connections = graph
                .get(&inner_value)
                .expect("inner should have connections");
            let nv = previous_connections
                .iter()
                .filter(|p| inner_connections.contains(p))
                .filter(|g| !seen.contains(g))
                .filter(|s| surrounds.contains(s)) // enforce outer layer
                .cloned()
                .next()
                .expect("should have 1 element in intersection");
            grid[ny][nx] = nv;
            seen.insert(nv);
            pv = nv;
        }
    }
}

fn process_grid_layer(
    graph: &HashMap<u32, Vec<u32>>,
    depth: u32,
    orient: &Orientation,
    spin: &Spin,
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
    let inner_grid = process_grid_layer(&pealed, depth + 1, orient, spin);
    let mut grid = wrap_grid(inner_grid);
    let surrounds = graph
        .keys()
        .filter(|k| !pealed.contains_key(k))
        .cloned()
        .collect::<Vec<u32>>();
    fill_in_surround(&mut grid, surrounds, graph, orient, spin);

    grid
}
fn find_coordinate(c: ControlCoordinate, grid: &[Vec<u32>]) -> (usize, usize) {
    let ((_, _), sid) = c;
    for (y, row) in grid.iter().enumerate() {
        for (x, e) in row.iter().enumerate() {
            if *e == sid {
                return (y, x);
            }
        }
    }
    panic!("must contain the search id");
}
fn validate_layout(grid: &[Vec<u32>], control_coordinates: &[ControlCoordinate]) -> bool {
    let real_coordinates = control_coordinates
        .iter()
        .map(|c| (find_coordinate(*c, grid), c.1))
        .collect::<Vec<ControlCoordinate>>();

    let rel_distances: Vec<(i32, i32)> = real_coordinates
        .iter()
        .zip(real_coordinates.iter().cycle().skip(1))
        .map(|(a, b)| get_relative_distance(a.clone(), b.clone()))
        .collect();
    let control_distances: Vec<(i32, i32)> = control_coordinates
        .iter()
        .zip(control_coordinates.iter().cycle().skip(1))
        .map(|(a, b)| get_relative_distance(a.clone(), b.clone()))
        .collect();

    rel_distances
        .iter()
        .zip(control_distances)
        .all(|(r, c)| r.0 == c.0 && r.1 == c.1)
}
fn build_grid(
    normalized: &HashMap<u32, Vec<u32>>,
    control_coordinates: Vec<ControlCoordinate>,
) -> Option<Vec<Vec<u32>>> {
    for spin in Spin::all() {
        for orient in Orientation::all() {
            info!("Orientation: {:?}", orient);
            let grid = process_grid_layer(normalized, 0, &orient, &spin);
            if validate_layout(&grid, &control_coordinates) {
                println!("Corrent orientation is {:?} ({:?}) ", orient, spin);
                return Some(grid);
            }
        }
    }
    None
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
    env_logger::init();
    let args = Args::parse();
    match parse_input(&args.input_file) {
        Ok(input) => {
            let normalized = normalize(input);
            if args.vebose {
                println!("Normalized graph");
                normalized
                    .iter()
                    .for_each(|(k, v)| println!("{}: {:?}", k, v));
            }
            println!("Normalized graph has length of: {}", normalized.len());
            println!("Expected grid size is: {}", usize::isqrt(normalized.len()));
            if !args.part2 {
                let result = get_central_value(&normalized);
                match result {
                    Some(s) => println!("Solution: {}", s),
                    None => println!("Have not found any solutions"),
                }
            } else {
                if !args.manual {
                    if args.control_coordinates_file.is_none() {
                        error!("control coordinates file was not provided ");
                        exit(3);
                    }
                    let control_coordinates_file = args
                        .control_coordinates_file
                        .expect("control coordinates file is requred in non manual mode");
                    let control_coordinates =
                        match parse_coordinates_input(&control_coordinates_file) {
                            Ok(coords) => coords,
                            Err(e) => {
                                error!(
                                    "failed to parse control coordinates from file {} Error: {}",
                                    control_coordinates_file, e
                                );
                                exit(3);
                            }
                        };
                    let grid = build_grid(&normalized, control_coordinates);
                    if grid.is_none() {
                        error!("failed to build grid");
                        exit(2);
                    }
                    let grid = grid.unwrap();
                    if args.vebose {
                        print_grid(&grid);
                    }
                    let coord_3 = find_coordinate(((56, 35), 3), &grid);
                    let shift = get_relative_distance(((56, 35), 3), (coord_3, 3));
                    let coord_2026 = find_coordinate(((0, 0), 2026), &grid);
                    println!(
                        "2026 has coordinates: {:?} answer should be [{},{}]",
                        coord_2026,
                        coord_2026.0 + (shift.0 as usize),
                        coord_2026.1 + (shift.1 as usize)
                    );
                } else {
                    let spin = if args.spin {
                        Spin::Counterclockwise
                    } else {
                        Spin::Clockwise
                    };
                    if args.orientation.is_none() {
                        error!("orientation option was not provided");
                        exit(5);
                    }
                    let orientation = args
                        .orientation
                        .expect("orientation should be provided in manual mode");
                    let grid = process_grid_layer(&normalized, 0, &orientation, &spin);
                    print_grid(&grid);
                }
            }
        }
        Err(e) => {
            error!("failed to parse input. Error: {}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        build_grid, get_first_surround_coordinate, normalize, parse_coordinates_input, parse_input,
        peal, process_grid_layer, shift_coordinates_by_relative, Orientation, Spin,
    };

    #[test]
    fn test_input_e2e_part1() {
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
    #[test]
    fn test_input_e2e_part2() {
        let input = parse_input("../test_input.txt");
        assert!(input.is_ok());
        let input = input.unwrap();
        let normalized = normalize(input);
        let control_coordinates = vec![((0, 0), 4), ((0, 2), 2), ((2, 1), 8)];
        let grid = build_grid(&normalized, control_coordinates);
        assert!(grid.is_some());
        let grid = grid.unwrap();
        assert_eq!(grid.len(), 3);
        assert_eq!(grid[1][1], 6);
        (1..=9)
            .into_iter()
            .for_each(|v| assert!(grid.iter().any(|r| r.contains(&v))));
    }
    #[test]
    fn test_process_grid_layer() {
        let input = parse_input("../test_input.txt");
        assert!(input.is_ok());
        let input = input.unwrap();
        let normalized = normalize(input);
        let grid = process_grid_layer(&normalized, 0, &Orientation::North, &Spin::Clockwise);
        assert_eq!(grid.len(), 3);
        assert_eq!(grid[1][1], 6);
        assert_eq!(grid, vec![vec![4, 1, 3], vec![9, 6, 8], vec![2, 5, 7]]);
        let grid = process_grid_layer(&normalized, 0, &Orientation::East, &Spin::Clockwise);
        assert_eq!(grid.len(), 3);
        assert_eq!(grid[1][1], 6);
        assert_eq!(grid, vec![vec![2, 9, 4], vec![5, 6, 1], vec![7, 8, 3]]);
        let grid = process_grid_layer(&normalized, 0, &Orientation::South, &Spin::Clockwise);
        assert_eq!(grid.len(), 3);
        assert_eq!(grid[1][1], 6);
        assert_eq!(grid, vec![vec![7, 5, 2], vec![8, 6, 9], vec![3, 1, 4]]);
        let grid = process_grid_layer(&normalized, 0, &Orientation::West, &Spin::Clockwise);
        assert_eq!(grid.len(), 3);
        assert_eq!(grid[1][1], 6);
        assert_eq!(grid, vec![vec![3, 8, 7], vec![1, 6, 5], vec![4, 9, 2]]);
        let grid = process_grid_layer(&normalized, 0, &Orientation::North, &Spin::Counterclockwise);
        assert_eq!(grid.len(), 3);
        assert_eq!(grid[1][1], 6);
        assert_eq!(grid, vec![vec![3, 1, 4], vec![8, 6, 9], vec![7, 5, 2]]);
        let grid = process_grid_layer(&normalized, 0, &Orientation::East, &Spin::Counterclockwise);
        assert_eq!(grid.len(), 3);
        assert_eq!(grid[1][1], 6);
        assert_eq!(grid, vec![vec![7, 8, 3], vec![5, 6, 1], vec![2, 9, 4]]);
        let grid = process_grid_layer(&normalized, 0, &Orientation::South, &Spin::Counterclockwise);
        assert_eq!(grid.len(), 3);
        assert_eq!(grid[1][1], 6);
        assert_eq!(grid, vec![vec![2, 5, 7], vec![9, 6, 8], vec![4, 1, 3]]);
        let grid = process_grid_layer(&normalized, 0, &Orientation::West, &Spin::Counterclockwise);
        assert_eq!(grid.len(), 3);
        assert_eq!(grid[1][1], 6);
        assert_eq!(grid, vec![vec![4, 9, 2], vec![1, 6, 5], vec![3, 8, 7]]);
    }
    #[test]
    fn test_input_e2e_part2_layout() {
        let input = parse_input("../test_input.txt");
        assert!(input.is_ok());
        let input = input.unwrap();
        let normalized = normalize(input);
        let control_coordinates = vec![((0, 0), 4), ((0, 2), 2), ((2, 1), 8)];
        let grid = build_grid(&normalized, control_coordinates);
        assert!(grid.is_some());
        let grid = grid.unwrap();
        assert_eq!(grid.len(), 3);
        assert_eq!(grid[1][1], 6);
        assert_eq!(grid, vec![vec![4, 9, 2], vec![1, 6, 5], vec![3, 8, 7]]);
    }
    #[test]
    fn test_get_first_surround_coordinate() {
        let coord = get_first_surround_coordinate(3, &Orientation::North);
        assert_eq!((0, 1), coord);
        let coord = get_first_surround_coordinate(5, &Orientation::South);
        assert_eq!((4, 2), coord);
        let coord = get_first_surround_coordinate(3, &Orientation::West);
        assert_eq!((1, 0), coord);
    }
    #[test]
    fn test_parse_input_control_coordinates() {
        let coords = parse_coordinates_input("../test_input_control_coordinates.txt");
        assert!(coords.is_ok());
        let coords = coords.unwrap();
        assert_eq!(coords.len(), 4);
        assert_eq!(coords[0], ((11, 20), 1));
        assert_eq!(coords[2], ((12, 20), 3));
        assert_eq!(coords[3], ((12, 22), 7));
    }

    #[test]
    fn test_parse_input_control_coordinates_e2e() {
        let coords = parse_coordinates_input("../test_input_control_coordinates.txt");
        assert!(coords.is_ok());
        let coords = coords.unwrap();
        assert_eq!(coords.len(), 4);
        let input = parse_input("../test_input.txt");
        assert!(input.is_ok());
        let input = input.unwrap();
        let normalized = normalize(input);
        assert_eq!(normalized.len(), 9);
        let actual_grid_size = normalized.len().isqrt();
        assert_eq!(actual_grid_size, 3);
        let relative_control_coords = shift_coordinates_by_relative(&coords, ((1, 0), 1));
        let grid =
            build_grid(&normalized, relative_control_coords.clone()).expect("grid should be built");
        for ((ry, rx), rid) in relative_control_coords {
            assert_eq!(grid[ry][rx], rid)
        }
    }

    #[test]
    fn test_with_input_control_coordinates_e2e() {
        let coords = parse_coordinates_input("../input_control_coordinates.txt");
        assert!(coords.is_ok());
        let coords = coords.unwrap();
        assert_eq!(coords.len(), 3);
        let input = parse_input("../input.txt");
        assert!(input.is_ok());
        let input = input.unwrap();
        let normalized = normalize(input);
        assert_eq!(normalized.len(), 1681);
        let actual_grid_size = normalized.len().isqrt();
        assert_eq!(actual_grid_size, 41);
        //let relative_control_coords = shift_coordinates_by_relative(&coords, ((1, 0), 1));
        //let grid = build_grid(&normalized, relative_control_coords.clone()).expect("grid should be built");
        let grid = build_grid(&normalized, coords.clone()).expect("grid should be built");
        assert_eq!(grid.len(), 41);
        //for ((ry, rx), rid) in coords {
        //    assert_eq!(grid[ry][rx], rid)
        //}
    }
}
