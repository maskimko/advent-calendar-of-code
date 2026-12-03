use clap::Parser;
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
    #[arg(required = true, name = "FILE")]
    input: String,
}
const TREE: char = '#';
const GROUND: char = '.';
type SquareCoordinates = (
    (usize, usize),
    (usize, usize),
    (usize, usize),
    (usize, usize),
);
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
fn analyze(grid: Vec<Vec<char>>) -> u16 {
    let mut found: u16 = 0;
    for (y, line) in grid.iter().enumerate() {
        for (x, _c) in line.iter().enumerate() {
            let coords_to_check = get_list_of_coords(x, y, line.len());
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
        println!("Reading input from file: {}", args.input);
    }
    if let Ok(grid) = read_input(&args.input) {
        if args.verbose {
            print_input(&grid);
        }
        if !verify_grid(&grid) {
            eprintln!(
                "grid verification failed. It contains other than {} and {} characters",
                TREE, GROUND
            );
            exit(1);
        } else if args.verbose {
            println!("OK grid verification passed")
        }
        let result = analyze(grid);
        println!("Found {} squares.", result);
    } else {
        eprintln!("error");
    }
}

#[cfg(test)]
mod tests {
    use crate::{analyze, read_input, verify_grid};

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
            let result = analyze(input);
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
            let result = analyze(input);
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
            let result = analyze(input);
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
            let result = analyze(input);
            assert_eq!(expected, result);
        }
    }
}
