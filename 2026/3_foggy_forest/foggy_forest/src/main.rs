use clap::Parser;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

#[derive(Parser, Debug)]
#[command(version, about = "advent calendar 2026 day 3", long_about = None)]
struct Args {
    #[arg(short, long, help = "Show verbose messages")]
    verbose: bool,
    #[arg(required = true, name = "FILE")]
    input: String,
}
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
fn read_input(file: String) -> Result<Vec<Vec<char>>, Box<dyn Error>> {
    let mut grid: Vec<Vec<char>> = vec![];
    if let Ok(lines) = read_lines(&file) {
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
fn print_input(grid: Vec<Vec<char>>) {
    for line in grid {
        for c in line {
            print!("{}", c)
        }
        println!()
    }
}
fn main() {
    let args = Args::parse();

    if args.verbose {
        println!("Reading input from file: {}", args.input);
    }
    if let Ok(grid) = read_input(args.input) {
        print_input(grid);
    } else {
        eprintln!("error");
    }
}
