use clap::Parser;
use env_logger::Env;
use log::{debug, error};
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::process::exit;

#[derive(Parser, Debug)]
#[command(version, about = "advent calendar 2026 day 3", long_about = None)]
struct Args {
    #[arg(short, long, help = "Show verbose messages")]
    verbose: bool,
    #[arg(short, long, help = "Check rotated squares")]
    rotated: bool,
    #[arg(required = true, name = "FILE")]
    input: String,
}
const TREE: char = '#';
const GROUND: char = '.';
type Coordinate = (usize, usize);
type SquareCoordinates = (Coordinate, Coordinate, Coordinate, Coordinate);
type SquareCoordinatesList = Vec<SquareCoordinates>;
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
fn read_input(file: &str) -> Result<Vec<Vec<char>>, Box<dyn Error>> {
    let mut grid: Vec<Vec<char>> = vec![];
    if let Ok(lines) = read_lines(file) {
        let mut expected_len: Option<usize> = None;
        for line in lines {
            let line = line?;
            match expected_len {
                None => expected_len = Some(line.len()),
                Some(l) if l != line.len() => {
                    return Err(format!(
                        "input line lengths are not constant. (had {}, encountered {})",
                        l,
                        line.len()
                    )
                    .into());
                }
                Some(_) => {}
            }
            grid.push(line.chars().collect());
        }
        Ok(grid)
    } else {
        Err("failed to read input file".into())
    }
}

fn print_input(grid: &Vec<Vec<char>>) {
    for line in grid {
        for c in line {
            print!("{}", c)
        }
        println!()
    }
}
fn get_edge_vectors(coord: Coordinate, length: usize) -> Vec<Coordinate> {
    // Get all remaining bottom right square cells without vertical edge,
    // those cells will be second ends fo the vector.
    // In other words get all possible rotations up to -90 degree (rotation right, but not
    // including 90 vertical edge)

    //validate
    if coord.0 >= length - 1 || coord.1 >= length - 1 {
        return vec![];
    }
    let mut second_ends: Vec<Coordinate> = vec![];
    for j in (coord.0)..length {
        for k in (coord.1 + 1)..length {
            second_ends.push((j, k));
        }
    }
    second_ends
}

fn try_coordinate(x: i16, y: i16, length: usize) -> Option<Coordinate> {
    if x < 0 || y < 0 {
        None
    } else {
        validate_coordinate((x as usize, y as usize), length)
    }
}
fn validate_coordinate(coord: Coordinate, length: usize) -> Option<Coordinate> {
    if coord.0 >= length || coord.1 >= length {
        None
    } else {
        Some(coord)
    }
}
fn get_square_coords_rotated(
    top_left: Coordinate,
    top_right: Coordinate,
    length: usize,
) -> Option<SquareCoordinates> {
    // Accepts the left top and right top corners coordinates,and calculates the rest of corners

    let top_left = validate_coordinate(top_left, length)?;
    let top_right = validate_coordinate(top_right, length)?;

    let delta_x: i16 = top_right.0 as i16 - top_left.0 as i16;
    let delta_y: i16 = top_right.1 as i16 - top_left.1 as i16;
    let delta_90_degree_x = -delta_x;
    let delta_90_degree_y = delta_y;
    let bottom_left_x = top_left.0 as i16 + delta_90_degree_y;
    let bottom_left_y = top_left.1 as i16 + delta_90_degree_x;
    debug!(
        "possible coordinate bottom left [{}:{}]",
        bottom_left_x, bottom_left_y
    );
    let bottom_left = try_coordinate(bottom_left_x, bottom_left_y, length)?;
    let bottom_right_x = bottom_left_x + delta_x;
    let bottom_right_y = bottom_left_y + delta_y;
    debug!(
        "possible coordinate bottom right [{}:{}]",
        bottom_right_x, bottom_right_y
    );
    let bottom_right = try_coordinate(bottom_right_x, bottom_right_y, length)?;
    Some((top_left, top_right, bottom_left, bottom_right))
}
fn get_list_of_coords_with_rotation(coord: Coordinate, length: usize) -> SquareCoordinatesList {
    if validate_coordinate(coord, length).is_none() {
        return vec![];
    }
    // implement me
    let coords = get_edge_vectors(coord, length)
        .into_iter()
        .filter_map(|c| get_square_coords_rotated(coord, c, length))
        .collect();
    coords
}
fn get_list_of_coords(x: usize, y: usize, length: usize) -> SquareCoordinatesList {
    if x >= length - 1 || y >= length - 1 {
        return vec![];
    }
    let mut coords: SquareCoordinatesList = vec![];
    let limit = length - if x > y { x } else { y };
    for d in 1..limit {
        if d + x >= length || d + y >= length {
            break;
        }
        coords.push(((x, y), (x, y + d), (x + d, y), (x + d, y + d)));
    }
    coords
}
fn verify(grid: &Vec<Vec<char>>, coords: SquareCoordinates) -> bool {
    if grid[coords.0 .0][coords.0 .1] == TREE
        && grid[coords.1 .0][coords.1 .1] == TREE
        && grid[coords.2 .0][coords.2 .1] == TREE
        && grid[coords.3 .0][coords.3 .1] == TREE
    {
        true
    } else {
        false
    }
}
fn analyze(grid: Vec<Vec<char>>, rotation: bool) -> u16 {
    let mut found: u16 = 0;
    for (y, line) in grid.iter().enumerate() {
        for (x, _c) in line.iter().enumerate() {
            let coords_to_check = if !rotation {
                get_list_of_coords(x, y, line.len())
            } else {
                get_list_of_coords_with_rotation((x, y), line.len())
            };
            for coords in coords_to_check.into_iter() {
                if verify(&grid, coords) {
                    found += 1;
                }
            }
        }
    }
    found
}
fn verify_grid(grid: &[Vec<char>]) -> bool {
    for line in grid.iter() {
        for c in line.iter() {
            match *c {
                TREE => {}
                GROUND => {}
                _ => {
                    eprintln!("unrecognized characted found {}", c);
                    return false;
                }
            }
        }
    }
    true
}
fn main() {
    let args = Args::parse();

    if args.verbose {
        env_logger::Builder::from_env(Env::default().default_filter_or("debug")).init();
    } else {
        env_logger::init();
    }

    debug!("Reading input from file: {}", args.input);
    if let Ok(grid) = read_input(&args.input) {
        print_input(&grid);
        if !verify_grid(&grid) {
            error!(
                "grid verification failed. It contains other than {} and {} characters",
                TREE, GROUND
            );
            exit(1);
        } else {
            debug!("OK grid verification passed")
        }
        let result = analyze(grid, args.rotated);
        println!("Found {} squares.", result);
    } else {
        error!("error reading input");
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        analyze, get_edge_vectors, get_square_coords_rotated, read_input, try_coordinate,
        validate_coordinate, verify_grid,
    };

    #[test]
    fn test_1_no_rotation() {
        let input_files = [
            "../test_input_1_square.1.txt",
            "../test_input_1_square.2.txt",
            "../test_input_1_square.3.txt",
            "../test_input_1_square.4.txt",
        ];
        let expected = 1;
        for file in input_files.iter() {
            let input = read_input(file);
            assert!(input.is_ok());
            let input = input.unwrap();
            assert!(verify_grid(&input));
            let result = analyze(input, false);
            assert_eq!(expected, result);
        }
    }
    #[test]
    fn test_2_no_rotation() {
        let input_files = [
            "../test_input_2_square.1.txt",
            "../test_input_2_square.2.txt",
            "../test_input_2_square.3.txt",
            "../test_input_2_square.4.txt",
        ];
        let expected = 2;
        for file in input_files.iter() {
            let input = read_input(file);
            assert!(input.is_ok());
            let input = input.unwrap();
            assert!(verify_grid(&input));
            let result = analyze(input, false);
            assert_eq!(expected, result);
        }
    }
    #[test]
    fn test_5_no_rotation() {
        let input_files = ["../test_input_5_square.1.txt"];
        let expected = 5;
        for file in input_files.iter() {
            let input = read_input(file);
            if let Err(ref e) = input {
                eprintln!("{}", e);
            }
            assert!(input.is_ok());
            let input = input.unwrap();
            assert!(verify_grid(&input));
            let result = analyze(input, false);
            assert_eq!(expected, result);
        }
    }
    #[test]
    fn test_30_no_rotation() {
        let input_files = ["../test_input_30_square.1.txt"];
        let expected = 30;
        for file in input_files.iter() {
            let input = read_input(file);
            assert!(input.is_ok());
            let input = input.unwrap();
            assert!(verify_grid(&input));
            let result = analyze(input, false);
            assert_eq!(expected, result);
        }
    }
    #[test]
    fn test_1_rotation() {
        let input_files = [
            "../test_input_1_square_rotated.1.txt",
            "../test_input_1_square_rotated.2.txt",
            "../test_input_1_square_rotated.3.txt",
            "../test_input_1_square_rotated.4.txt",
        ];
        let expected = 1;
        for file in input_files.iter() {
            let input = read_input(file);
            assert!(input.is_ok());
            let input = input.unwrap();
            assert!(verify_grid(&input));
            let result = analyze(input, true);
            assert_eq!(expected, result);
        }
    }
    #[test]
    fn test_5_rotation() {
        let input_files = ["../test_input_5_square_rotated.1.txt"];
        let expected = 5;
        for file in input_files.iter() {
            let input = read_input(file);
            assert!(input.is_ok());
            let input = input.unwrap();
            assert!(verify_grid(&input));
            let result = analyze(input, true);
            assert_eq!(expected, result);
        }
    }
    #[test]
    fn test_6_rotation() {
        let input_files = [
            "../test_input_6_square_rotated.1.txt",
            "../test_input_6_square_rotated.2.txt",
        ];
        let expected = 6;
        for file in input_files.iter() {
            let input = read_input(file);
            assert!(input.is_ok());
            let input = input.unwrap();
            assert!(verify_grid(&input));
            let result = analyze(input, true);
            assert_eq!(expected, result);
        }
    }
    #[test]
    fn test_196_rotation() {
        let input_files = ["../test_input_196_square_rotated.1.txt"];
        let expected = 196;
        for file in input_files.iter() {
            let input = read_input(file);
            assert!(input.is_ok());
            let input = input.unwrap();
            assert!(verify_grid(&input));
            let result = analyze(input, true);
            assert_eq!(expected, result);
        }
    }
    #[test]
    fn test_get_edge_vectors() {
        let result_1 = get_edge_vectors((0, 0), 2);
        assert_eq!(result_1, vec![(0, 1), (1, 1)]);
    }
    #[test]
    fn test_get_edge_vectors_6() {
        let result_1 = get_edge_vectors((0, 2), 6);
        assert_eq!(
            result_1,
            vec![
                (0, 3),
                (0, 4),
                (0, 5),
                (1, 3),
                (1, 4),
                (1, 5),
                (2, 3),
                (2, 4),
                (2, 5),
                (3, 3),
                (3, 4),
                (3, 5),
                (4, 3),
                (4, 4),
                (4, 5),
                (5, 3),
                (5, 4),
                (5, 5)
            ]
        );
    }
    #[test]
    fn test_get_edge_vectors_none() {
        let result_1 = get_edge_vectors((1, 1), 2);
        assert_eq!(result_1, vec![]);
        let result_2 = get_edge_vectors((0, 1), 2);
        assert_eq!(result_2, vec![]);
        let result_3 = get_edge_vectors((1, 0), 2);
        assert_eq!(result_3, vec![]);
    }
    #[test]
    fn test_validate_coordinate() {
        let result_1 = validate_coordinate((0, 1), 2);
        assert_eq!(result_1, Some((0, 1)));
        let result_2 = validate_coordinate((1, 1), 2);
        assert_eq!(result_2, Some((1, 1)));
        let result_3 = validate_coordinate((1, 0), 2);
        assert_eq!(result_3, Some((1, 0)));
    }
    #[test]
    fn test_validate_coordinate_invalid() {
        let result_1 = validate_coordinate((0, 2), 2);
        assert_eq!(result_1, None);
        let result_2 = validate_coordinate((3, 1), 2);
        assert_eq!(result_2, None);
        let result_3 = validate_coordinate((1, 5), 4);
        assert_eq!(result_3, None);
    }
    #[test]
    fn test_try_coordinate() {
        let result_1 = try_coordinate(0, 1, 2);
        assert_eq!(result_1, Some((0, 1)));
    }
    #[test]
    fn test_try_coordinate_invalid() {
        let result_1 = try_coordinate(3, 1, 2);
        assert_eq!(result_1, None);
        let result_2 = try_coordinate(-2, 1, 3);
        assert_eq!(result_2, None);
    }
    #[test]
    fn test_get_square_coords_rotated_none_2() {
        let result = get_square_coords_rotated((0, 0), (1, 1), 2);
        assert_eq!(result, None);
    }
    #[test]
    fn test_get_square_coords_rotated_2() {
        let result = get_square_coords_rotated((0, 0), (0, 1), 2);
        assert_eq!(result, Some(((0, 0), (0, 1), (1, 0), (1, 1))));
        let result = get_square_coords_rotated((0, 0), (0, 2), 3);
        assert_eq!(result, Some(((0, 0), (0, 2), (2, 0), (2, 2))));
    }
    #[test]
    fn test_get_square_coords_rotated_3() {
        let result = get_square_coords_rotated((0, 1), (1, 2), 3);
        assert_eq!(result, Some(((0, 1), (1, 2), (1, 0), (2, 1))));
    }
    #[test]
    fn test_get_square_coords_rotated_none_3() {
        let result = get_square_coords_rotated((0, 0), (1, 1), 3);
        assert_eq!(result, None);
    }
    #[test]
    fn test_get_square_coords_rotated_6() {
        let result = get_square_coords_rotated((0, 2), (2, 5), 6);
        assert_eq!(result, Some(((0, 2), (2, 5), (3, 0), (5, 3))));
    }
    #[test]
    fn test_get_square_coords_rotated_none_6() {
        let result = get_square_coords_rotated((0, 2), (2, 5), 3);
        assert_eq!(result, None);
        let result = get_square_coords_rotated((0, 2), (4, 5), 6);
        assert_eq!(result, None);
    }
}
