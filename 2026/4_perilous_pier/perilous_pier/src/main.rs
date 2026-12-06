use clap::Parser;
use log::LevelFilter;
use log::{debug, error, info};
use std::collections::VecDeque;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::exit;

const PATTERN: &'static str = "roygbv";
const WILDCARD: char = '?';
#[derive(Debug, Parser)]
#[command(version, about= "Day 4 of advent calendar of code 2026", long_about = None)]
struct Args {
    #[arg(short, long, help = "Display verbose output")]
    verbose: bool,

    #[arg(short = '1', long, help = "merge all input to be one line")]
    oneline: bool,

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
fn search_pattern_offset_len(barcode: &str, step: usize, offset: Option<usize>) -> Option<usize> {
    // Probes the len of the patter repetition
    let char_set: Vec<char> = barcode
        .chars()
        .skip(offset.unwrap_or(0))
        .step_by(step)
        .filter(|c| *c != WILDCARD)
        .collect();
    let mut cs_iter = char_set.iter();
    if char_set.is_empty() {
        // means all elements are wildcards, so we can return step as a pattern len
        return Some(step);
    }
    let first = cs_iter.next()?;
    if cs_iter.all(|c| c == first) {
        Some(step)
    } else {
        None
    }
}
fn search_pattern_len(barcode: &str) -> Option<usize> {
    for step in 1..=barcode.len() {
        match search_pattern_offset_len(barcode, step, Some(0)) {
            None => continue,
            Some(l) => {
                //Check the rest of the pattern length
                let mut probe_result = true;
                for o in 1..=(step - 1) {
                    probe_result =
                        probe_result && search_pattern_offset_len(barcode, step, Some(o)).is_some();
                }
                if probe_result {
                    return Some(l);
                }
            }
        }
    }
    None
}
fn discard_search(to_check: &str, barcode: &str) -> bool {
    // returns true if the search does not make any sense
    if to_check.len() > barcode.len() {
        debug!("something wrong, string to check length is bigger than barcode length. This is definitely wrong!");
        return true;
    }
    //let repeat_ratio = barcode.len() / to_check(len);
    for (i, c) in to_check.chars().enumerate() {
        let b_char = barcode.chars().nth(i).unwrap();
        if c != b_char && b_char != WILDCARD {
            return true;
        }
    }
    false
}
#[allow(unused)]
fn search_pattern_bfs(initial: String, barcode: &str) -> Option<String> {
    // search the pattern broad first
    let mut found: Option<String> = None;
    let mut queue: VecDeque<String> = VecDeque::new();
    queue.push_back(initial);
    loop {
        let to_check = queue.pop_front();
        if to_check.is_none() {
            debug!("queue is empty");
            break;
        }
        let to_check = to_check.unwrap();
        let to_check_len = to_check.len();
        if to_check_len > barcode.len() {
            break;
        }
        let validation_result = validate_pattern(&to_check, barcode);
        if validation_result {
            match found {
                None => {
                    info!("found new valid pattern '{}' for the first time", &to_check);
                    found = Some(to_check);
                    break;
                }
                Some(r) if r.len() > to_check_len => {
                    info!("found a shorter valid pattern '{}'", &to_check);
                    found = Some(to_check);
                    break;
                }
                Some(_) => {
                    debug!("another valid pattern, that does not worth updating");
                }
            };
        } else {
            if discard_search(&to_check, barcode) {
                debug!("pruning branch {}", &to_check);
                continue;
            }
            let b_char = barcode.chars().nth(to_check_len);
            match b_char {
                None => {
                    debug!("reached the end of barcode")
                }
                Some(c) => match c {
                    _ if PATTERN.contains(c) => {
                        queue.push_back(format!("{}{}", to_check, c));
                    }
                    '?' => {
                        for p in PATTERN.chars() {
                            queue.push_back(format!("{}{}", to_check, p));
                        }
                    }
                    _ => {
                        error!("got invalid character {} in barcode", c);
                        exit(1);
                    }
                },
            }
        }
    }
    found
}
fn search_pattern_dfs(initial: String, barcode: &str) -> Option<String> {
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
                    if let Some(w) = search_pattern_dfs(to_check, barcode) {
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
                if let Some(w) = search_pattern_dfs(to_check, barcode) {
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
    search_pattern_dfs(String::new(), &barcode)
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
fn onelinearize(input: Vec<String>) -> String {
    input
        .into_iter()
        .reduce(|acc, s| acc + &s)
        .expect("make one line should not give any errors")
}
fn process_input(input: Vec<String>, oneliner: bool) -> usize {
    let mut counter: usize = 0;
    if oneliner {
        let bigline: String = onelinearize(input);
        let program_len = validate_barcode(&bigline)
            .as_ref()
            .and_then(|b| search_pattern_len(b));
        if let Some(l) = program_len {
            counter += l;
        }
    } else {
        for line in input {
            let program = process_bar_code(&line);
            if let Some(p) = program {
                counter += p.len();
            }
        }
    }
    counter
}
fn main() {
    let args = Args::parse();
    if args.verbose {
        simple_logging::log_to_stderr(LevelFilter::Debug);
    }

    let lines: Vec<String> = read_input(&args.file).expect("should be able to read the file");
    let result = process_input(lines, args.oneline);
    println!("Result: {}", result);
}
#[cfg(test)]
mod tests {
    use crate::{
        discard_search, onelinearize, process_bar_code, process_input, read_input,
        search_pattern_bfs, search_pattern_dfs, search_pattern_len, search_pattern_offset_len,
        validate_barcode, validate_pattern,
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
    fn test_search_pattern_dfs_known() {
        let barcode = "rgbrgbrgbr";
        let result = search_pattern_dfs(String::new(), barcode);

        assert_eq!(result, Some("rgb".to_string()));
        let barcode = "??b?????";
        let result = search_pattern_dfs(String::new(), barcode);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result, "b".to_string());
    }
    #[test]
    fn test_search_pattern_dfs_unknown() {
        let barcode = "o??v???y";
        let result = search_pattern_dfs(String::new(), barcode);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.len(), 5);
        let barcode = "??bg?v??";
        let result = search_pattern_dfs(String::new(), barcode);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.len(), 4);
    }
    #[test]
    fn test_process_input_1() {
        let input_file = "../test_input_1.txt";
        let lines: Vec<String> = read_input(input_file).expect("should be able to read the file");
        let result = process_input(lines, false);
        assert_eq!(result, 3);
    }
    #[test]
    fn test_process_input_16() {
        let input_file = "../test_input_16.txt";
        let lines: Vec<String> = read_input(input_file).expect("should be able to read the file");
        let result = process_input(lines, false);
        assert_eq!(result, 16);
    }
    #[test]
    fn test_onelinearize() {
        let input = vec!["one", "two", "three", "", "four"]
            .into_iter()
            .map(String::from)
            .collect();
        let result = onelinearize(input);
        assert_eq!(result, "onetwothreefour");
    }
    #[test]
    fn test_onelinearize_patterns() {
        let input = vec![
            "rro??", "?g", "?g???", "??r?????", "??g?", "??", "yy?v?o", "???v", "b?g??",
            "?y??v?or", "????r?o", "??", "?????", "?r??v?r",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let result = onelinearize(input);
        assert_eq!(
            result,
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
        );
    }
    #[test]
    fn test_search_pattern_bfs_known() {
        let barcode = "rgbrgbrgbr";
        let result = search_pattern_bfs(String::new(), barcode);

        assert_eq!(result, Some("rgb".to_string()));
        let barcode = "??b?????";
        let result = search_pattern_bfs(String::new(), barcode);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result, "b".to_string());
    }
    #[test]
    fn test_search_pattern_bfs_unknown() {
        let barcode = "o??v???y";
        let result = search_pattern_bfs(String::new(), barcode);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.len(), 5);
        let barcode = "??bg?v??";
        let result = search_pattern_bfs(String::new(), barcode);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.len(), 4);
    }
    #[test]
    fn test_search_pattern_bfs_short_unknown() {
        let barcode = "?ro?";
        let result = search_pattern_bfs(String::new(), barcode);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result, "or");
    }
    // Commented out, because it take too long to calculate it with BFS
    //#[test]
    //fn test_search_pattern_bfs_long_unknown() {
    //    let barcode = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
    //    let result = search_pattern_bfs(String::new(), barcode);
    //    assert!(result.is_some());
    //    let result = result.unwrap();
    //    assert_eq!(result.len(), 16);
    //}
    #[test]
    fn test_search_pattern_len_long_unknown() {
        let barcode = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        let result = search_pattern_len(barcode);
        assert!(result.is_some());
        assert_eq!(result, Some(16));
    }
    #[test]
    fn test_discard_search() {
        let barcode = "rro???g?";
        let result = discard_search("r", barcode);
        assert!(!result);
        let result = discard_search("o", barcode);
        assert!(result);
        let result = discard_search("rrcv", barcode);
        assert!(result);
        let result = discard_search("rro", barcode);
        assert!(!result);
        let result = discard_search("rrovvvgv", barcode);
        assert!(!result);
    }
    #[test]
    fn test_search_pattern_len() {
        let barcode = "rrrrr";
        let pattern_len = search_pattern_len(barcode);
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(1));
        let barcode = "ovovovov";
        let pattern_len = search_pattern_len(barcode);
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(2));
        let barcode = "obgobgobg";
        let pattern_len = search_pattern_len(barcode);
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(3));
        let barcode = "rbyov";
        let pattern_len = search_pattern_len(barcode);
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(barcode.len()));
    }
    #[test]
    fn test_search_pattern_len_with_unknowns() {
        let barcode = "??bg?v??";
        let pattern_len = search_pattern_len(barcode);
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(4));
        let barcode = "???";
        let pattern_len = search_pattern_len(barcode);
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(1));
    }
    #[test]
    fn test_search_pattern_offset_len() {
        let barcode = "rrrrr";
        let pattern_len = search_pattern_offset_len(barcode, 1, Some(0));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(1));
        let barcode = "ovovovov";
        let pattern_len = search_pattern_offset_len(barcode, 1, Some(0));
        assert!(pattern_len.is_none());
        let pattern_len = search_pattern_offset_len(barcode, 2, Some(0));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(2));
        let pattern_len = search_pattern_offset_len(barcode, 2, Some(1));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(2));
        let barcode = "obgobgobg";
        let pattern_len = search_pattern_offset_len(barcode, 3, Some(0));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(3));
        let barcode = "rbyov";
        let pattern_len = search_pattern_offset_len(barcode, 1, Some(0));
        assert!(pattern_len.is_none());
        let pattern_len = search_pattern_offset_len(barcode, barcode.len(), Some(0));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(barcode.len()));
    }
    #[test]
    fn test_search_pattern_offset_len_with_unknowns() {
        let barcode = "rr??r";
        let pattern_len = search_pattern_offset_len(barcode, 1, Some(0));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(1));
        let barcode = "?vo???ov";
        let pattern_len = search_pattern_offset_len(barcode, 1, Some(0));
        assert!(pattern_len.is_none());
        let pattern_len = search_pattern_offset_len(barcode, 2, Some(0));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(2));
        let pattern_len = search_pattern_offset_len(barcode, 2, Some(1));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(2));
        let barcode = "???ob???g";
        let pattern_len = search_pattern_offset_len(barcode, 3, Some(0));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(3));
        let barcode = "r?yov";
        let pattern_len = search_pattern_offset_len(barcode, 1, Some(0));
        assert!(pattern_len.is_none());
        let pattern_len = search_pattern_offset_len(barcode, barcode.len(), Some(0));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(barcode.len()));
        let barcode = "??bg?v??";
        let pattern_len = search_pattern_offset_len(barcode, 1, Some(0));
        assert!(pattern_len.is_none());
        let pattern_len = search_pattern_offset_len(barcode, 2, Some(1));
        assert!(pattern_len.is_none());
        let pattern_len = search_pattern_offset_len(barcode, 3, Some(0));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(3));
        let pattern_len = search_pattern_offset_len(barcode, 3, Some(2));
        assert!(pattern_len.is_none());
        let pattern_len = search_pattern_offset_len(barcode, 4, Some(0));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(4));
        let pattern_len = search_pattern_offset_len(barcode, 4, Some(1));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(4));
        let pattern_len = search_pattern_offset_len(barcode, 4, Some(2));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(4));
        let pattern_len = search_pattern_offset_len(barcode, 4, Some(3));
        assert!(pattern_len.is_some());
        assert_eq!(pattern_len, Some(4));
    }
}
