use clap::Parser;
use std::collections::HashMap;
use std::error::Error;
use std::fs::read_to_string;
use std::io::{self, BufRead};
use std::process::exit;
use std::result::Result;
use std::{env, path};

#[derive(Parser, Debug)]
#[command(version, about = "Top/bottom N most frequent values multiplied", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "3", allow_negative_numbers = true)]
    top: i32,
    file: Option<String>,
}
fn read_lines(filename: &str) -> Result<Vec<i32>, Box<dyn Error>> {
    read_to_string(filename)?
        .lines()
        .map(|s| s.parse::<i32>())
        .collect::<Result<Vec<i32>, _>>()
        .map_err(Into::into)
}
fn read_lines_from_stdin() -> Result<Vec<i32>, Box<dyn Error>> {
    let stdin = io::stdin().lock();

    stdin
        .lines()
        .map(|line| Ok::<i32, Box<dyn Error>>(line?.parse::<i32>()?))
        .collect::<Result<Vec<i32>, _>>()
        .map_err(Into::into)
}

fn top_n(values: Vec<i32>, n: i32) -> Vec<(i32, usize)> {
    let counted: HashMap<i32, usize> = values.iter().fold(HashMap::new(), |mut map, &v| {
        *map.entry(v).or_insert(0) += 1;
        map
    });
    let mut pairs: Vec<(i32, usize)> = counted.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>();

    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    if n == 0 {
        return vec![];
    } else if n > 0 {
        pairs.truncate(n as usize);
    } else {
        pairs.reverse();
        pairs.truncate(-n as usize);
    }
    pairs
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Args::parse();
    let n = cli.top;

    let values = match cli.file.as_deref() {
        Some(filepath) => read_lines(filepath)?,
        None => read_lines_from_stdin()?,
    };
    if n.abs() as usize > values.len() {
        eprintln!("list size {} is shorter than requested {}", values.len(), n);
        exit(1);
    }
    let most_frequent = top_n(values, n);
    let product: i32 = most_frequent.iter().map(|&(n, _)| n).product();

    println!("result: {}", product);
    Ok(())
}
