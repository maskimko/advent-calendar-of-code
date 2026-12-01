use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs::read_to_string;
use std::io::{self, BufRead};
use std::process::exit;
use std::result::Result;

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

fn top_3(values: Vec<i32>) -> Vec<(i32, usize)> {
    let counted: HashMap<i32, usize> = values.iter().fold(HashMap::new(), |mut map, &v| {
        *map.entry(v).or_insert(0) += 1;
        map
    });
    let mut pairs: Vec<(i32, usize)> = counted.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>();

    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    pairs.truncate(3);
    pairs
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let input_file: &str;
    let values: Vec<i32> = if args.len() == 1 {
        read_lines_from_stdin()?
    } else if args.len() == 2 {
        input_file = &args[1];
        read_lines(input_file)?
    } else {
        eprintln!("usage: {} [FILE]", args[0]);
        exit(1);
    };
    let most_frequent = top_3(values);
    let product: i32 = most_frequent.iter().map(|&(n, _)| n).product();

    println!("result: {}", product);
    Ok(())
}
