use clap::Parser;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

const PATTERN: &'static str = "roygbv";
const WILDCARD: char = '?';
#[derive(Debug, Parser)]
#[command(version, about= "Day 4 of advent calendar of code 2026", long_about = None)]
struct Args {
    #[arg(short, long, help = "Display verbose output")]
    verbose: bool,

    #[arg(help = "Input file")]
    file: String,
}
fn read_input(file: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let input = File::open(file)?;
    let lines: Vec<String> = BufReader::new(input).lines().collect::<Result<_, _>>()?;
    Ok(lines)
}
fn validate_pattern(sample: &str, barcode: &str) -> bool {
    // returns true if pattern repetition can fit the barcode

    //if sample is invalid barcode exit early
    if validate_barcode(sample).is_none() {
        return false;
    }

    let mut buf: Vec<char> = vec![];
    let mut sample_i = sample.chars();
    while buf.len() < barcode.len() {
        match sample_i.next() {
            Some(c) => buf.push(c),
            None => sample_i = sample.chars(),
        }
    }
    if buf.len() != barcode.len() {
        return false;
    }
    for (n, c) in buf.iter().enumerate() {
        if let Some(ref current_char) = barcode.chars().nth(n) {
            if *current_char != *c && *current_char != WILDCARD {
                return false;
            }
        }
    }
    true
}
fn search_pattern(initial: String, barcode: &str) -> Option<String> {
    // search for the repetition pattern, incrementing the length of it gradually, given initial
    // pattern
    if initial.len() >= barcode.len() {
        return validate_barcode(&initial).and_then(|b| {
            if validate_pattern(&b, barcode) {
                Some(b)
            } else {
                None
            }
        });
    }
    let mut found: Option<String> = None;
    let ptr = initial.len();
    match barcode.chars().nth(ptr) {
        Some(c) if c == '?' => {
            for x in PATTERN.chars() {
                let mut to_check = initial.clone();
                to_check.push(x);

                if validate_pattern(&to_check, barcode) {
                    if found.is_none() || to_check.len() < found.as_ref().map(|f| f.len()).unwrap()
                    {
                        found = Some(to_check);
                    }
                } else {
                    if let Some(w) = search_pattern(to_check, barcode) {
                        if found.is_none() || w.len() < found.as_ref().map(|f| f.len()).unwrap() {
                            found = Some(w);
                        }
                    }
                }
            }
            return found;
        }
        Some(c) => {
            let mut to_check = initial.clone();
            to_check.push(c);
            if validate_pattern(&to_check, barcode) {
                if found.is_none() || to_check.len() < found.as_ref().map(|f| f.len()).unwrap() {
                    found = Some(to_check);
                }
            } else {
                if let Some(w) = search_pattern(to_check, barcode) {
                    if found.is_none() || w.len() < found.as_ref().map(|f| f.len()).unwrap() {
                        found = Some(w);
                    }
                }
            }
        }
        None => {
            return None;
        }
    };
    found
}
fn process_bar_code(barcode: &str) -> Option<String> {
    // accepts broken barcode, and returns miniman possible program to fix it
    let barcode = validate_barcode(barcode)?;
    search_pattern(String::new(), &barcode)
}
fn validate_barcode(barcode: &str) -> Option<String> {
    // returns Some(String barcode) if the barcode is valid, and None if it is not valid
    if barcode.is_empty() {
        return None;
    }
    for c in barcode.chars() {
        if c != WILDCARD && !PATTERN.contains(c) {
            return None;
        }
    }
    Some(barcode.to_string())
}
fn process_input(input: Vec<String>) -> usize {
    let mut counter: usize = 0;
    for line in input {
        let program = process_bar_code(&line);
        if let Some(p) = program {
            counter += p.len();
        }
    }
    counter
}
fn main() {
    let args = Args::parse();
    let lines: Vec<String> = read_input(&args.file).expect("should be able to read the file");
    let result = process_input(lines);
    println!("Result: {}", result);
}
#[cfg(test)]
mod tests {
    use crate::{
        process_bar_code, process_input, read_input, search_pattern, validate_barcode,
        validate_pattern,
    };

    #[test]
    fn test_open_pattern() {
        let input = read_input("../test_input_1.txt").unwrap();
        assert_eq!(input.len(), 1);
        if let Some(barcode) = input.iter().next() {
            let result = process_bar_code(barcode);
            assert!(result.is_some());
            let result = result.unwrap();

            assert_eq!(result.len(), 3);
            assert_eq!(result, "rgb".to_string());
        } else {
            assert!(false, "failed to get barcode from test input 1");
        }
    }

    #[test]
    fn test_validate_pattern_single() {
        let barcode = "rrrrrr";
        let sample = "r";
        let result = validate_pattern(&sample, &barcode);
        assert!(result);
        let barcode = "rvor";
        let sample = "rvo";
        let result = validate_pattern(&sample, &barcode);
        assert!(result);
    }
    #[test]
    fn test_validate_barcode_invalid() {
        let barcode = "rrrrrn";
        let result = validate_barcode(&barcode);
        assert!(result.is_none());
        assert!(validate_barcode("").is_none());
    }
    #[test]
    fn test_validate_barcode() {
        let barcode = "rrrrro";
        let result = validate_barcode(&barcode);
        assert!(result.is_some());
        assert!(validate_barcode("ggg").is_some());
    }
    #[test]
    fn test_validate_pattern_single_negative() {
        let barcode = "rrrrrr";
        let sample = "o";
        let result = validate_pattern(&sample, &barcode);
        assert!(!result);
    }
    #[test]
    fn test_validate_pattern_single_invalid() {
        let barcode = "rrrrrr";
        let sample = "m";
        let result = validate_pattern(&sample, &barcode);
        assert!(!result);
    }
    #[test]
    fn test_search_pattern_known() {
        let barcode = "rgbrgbrgbr";
        let result = search_pattern(String::new(), barcode);

        assert_eq!(result, Some("rgb".to_string()));
        let barcode = "??b?????";
        let result = search_pattern(String::new(), barcode);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result, "b".to_string());
    }
    #[test]
    fn test_search_pattern_unknown() {
        let barcode = "o??v???y";
        let result = search_pattern(String::new(), barcode);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.len(), 5);
        let barcode = "??bg?v??";
        let result = search_pattern(String::new(), barcode);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.len(), 4);
    }
    #[test]
    fn test_process_input_1() {
        let input_file = "../test_input_1.txt";
        let lines: Vec<String> = read_input(input_file).expect("should be able to read the file");
        let result = process_input(lines);
        assert_eq!(result, 3);
    }
    #[test]
    fn test_process_input_16() {
        let input_file = "../test_input_16.txt";
        let lines: Vec<String> = read_input(input_file).expect("should be able to read the file");
        let result = process_input(lines);
        assert_eq!(result, 16);
    }
}
