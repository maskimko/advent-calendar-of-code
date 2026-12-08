use clap::Parser;
use core::fmt;
use regex::{regex, Regex};
use std::collections::{HashMap, VecDeque};
use std::error::Error;
use std::fs::read_to_string;
use std::process::exit;
use std::str::FromStr;
use std::sync::LazyLock;
#[derive(Parser, Debug)]
#[command(
    version,
    about = "Day 5 task of Advent Calendar of Code 2026",
    long_about = "Day 5 task of Advent Calendar of Code 2026 URL: https://adventofcode.com/2026/day/5"
)]
struct Args {
    #[arg(help = "Input file to read in the task")]
    input: String,
    #[arg(long, help = "Solve for part 2")]
    part2: bool,
}
const OCT: &str = "oct";
const BKSP: &str = "bksp";
const INITIAL_BUTTON: Button = Button::V(0);
static VALUE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[ *(?P<value>\d) *\]").unwrap());
static MULTIPLY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[ *\*(?P<value>\d) *\]").unwrap());
static DIVIDE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[ *\/(?P<value>\d) *\]").unwrap());
static REPLACE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[ *\/(?P<from>\d) *-> *(?P<to>\d) *\]").unwrap());
static OCTAL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[ *{OCT} *\]").unwrap());
static BACKSPACE_RE: LazyLock<Regex> = LazyLock::new(|| {
    let pattern = format!(r"\[ *{} *\]", regex::escape(BKSP));
    Regex::new(&pattern).unwrap()
});

#[derive(Debug, Eq, PartialEq, Clone)]
enum Button {
    V(u32),
    M(u32),
    D(u32),
    R(u32, u32),
    O,
    B,
}

impl Button {
    fn apply(&self, value: u32) -> u32 {
        match self {
            Button::V(v) => {
                if value == 0 {
                    *v
                } else {
                    (value.to_string() + &v.to_string()).parse().unwrap()
                }
            }
            Button::M(v) => value * v,
            Button::D(v) => value / v,
            Button::R(f, t) => value
                .to_string()
                .replace(&f.to_string(), &t.to_string())
                .parse()
                .unwrap(),
            Button::B => {
                let mut str_val = value.to_string();
                str_val.truncate(str_val.len() - 1);
                if str_val.is_empty() {
                    0
                } else {
                    str_val.parse().unwrap()
                }
            }
            Button::O => format!("{:o}", value).parse().unwrap(),
        }
    }
}
#[derive(Debug, Eq, PartialEq)]
struct ParseButtonError {
    msg: String,
}
impl ParseButtonError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            msg: message.into(),
        }
    }
}
impl fmt::Display for ParseButtonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.msg)
    }
}
impl From<&str> for ParseButtonError {
    fn from(value: &str) -> Self {
        ParseButtonError::new(value)
    }
}
impl Error for ParseButtonError {}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::V(v) => write!(f, "[{}]", v),
            Button::M(v) => write!(f, "[*{}]", v),
            Button::D(v) => write!(f, "[/{}]", v),
            Button::R(from, to) => write!(f, "[{}->{}]", from, to),
            Button::O => f.write_str(format!("[{}]", OCT).as_str()),
            Button::B => f.write_str(format!("[{}]", BKSP).as_str()),
        }
    }
}
impl From<Button> for String {
    fn from(value: Button) -> Self {
        match value {
            Button::V(v) => format!("[{}]", v),
            Button::M(v) => format!("[*{}]", v),
            Button::D(v) => format!("[/{}]", v),
            Button::R(f, t) => format!("[{}->{}]", f, t),
            Button::O => String::from("[oct]"),
            Button::B => String::from("[bksp]"),
        }
    }
}
impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let inner = value
            .trim()
            .strip_prefix("[")
            .and_then(|s| s.strip_suffix("]"))
            .ok_or("button string representation should be surrounded by [ and ]")?;
        match inner {
            OCT => Ok(Self::O),
            BKSP => Ok(Self::B),
            _ => {
                if let Some(n) = inner.trim().strip_prefix("*") {
                    return n
                        .trim()
                        .parse::<u32>()
                        .map(Button::M)
                        .map_err(|e| ParseButtonError::new(e.to_string()));
                }
                if let Some(n) = inner.trim().strip_prefix("/") {
                    let n = n
                        .trim()
                        .parse::<u32>()
                        .map_err(|e| ParseButtonError::new(e.to_string()))?;
                    if n == 0 {
                        return Err(ParseButtonError::new(
                            "refused to create button with division by '0'",
                        ));
                    }
                    return Ok(Button::D(n));
                }
                if let Some((from, to)) = inner.split_once("->") {
                    let f: u32 = from
                        .trim()
                        .parse::<u32>()
                        .map_err(|e| ParseButtonError::new(e.to_string()))?;
                    let t: u32 = to
                        .trim()
                        .parse::<u32>()
                        .map_err(|e| ParseButtonError::new(e.to_string()))?;
                    return Ok(Button::R(f, t));
                }
                let digit = inner.trim();
                if digit.len() != 1 || !digit.as_bytes()[0].is_ascii_digit() {
                    return Err(ParseButtonError::new(format!(
                        "Button can contain only single digit number, but input has '{}'",
                        digit
                    )));
                }
                digit.parse::<u32>().map(Button::V).map_err(|e| {
                    format!("failed to parse inner content of the button '{}'", e)
                        .as_str()
                        .into()
                })
            }
        }
    }
}

fn read_input(file: &str) -> Result<Vec<Button>, Box<dyn Error>> {
    let contents = read_to_string(file)?;
    let buttons: Vec<Button> = contents
        .split_whitespace()
        .map(Button::from_str)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(buttons)
}
fn calculate_result(sequence: &Vec<Button>) -> u32 {
    let mut value = 0;
    sequence.iter().for_each(|b| value = b.apply(value));
    value
}
fn permutate_times(buttons: &Vec<Button>, times: u8) -> Option<Vec<Vec<Button>>> {
    if times == 0 {
        return None;
    }
    let prev_result = permutate_times(buttons, times - 1);
    let mut result: Vec<Vec<Button>> = vec![];
    for b in buttons {
        if let Some(ref previous) = prev_result {
            for pr in previous {
                let mut row = vec![b.clone()];
                pr.iter().for_each(|p| row.push(p.clone()));
                result.push(row);
            }
        } else {
            result.push(vec![b.clone()]);
        }
    }
    if let Some(previous) = prev_result {
        for pr in previous.into_iter() {
            result.push(pr);
        }
    }
    Some(result)
}
fn permutate_digits_bfs(buttons: &[Button], digits_limit: u8) -> HashMap<u32, Vec<Button>> {
    let mut mapping: HashMap<u32, Vec<Button>> = HashMap::new();
    let mut queue: VecDeque<(u32, Button)> = VecDeque::new();
    buttons.iter().for_each(|b| queue.push_back((0, b.clone())));
    while !queue.is_empty() {
        if let Some((value, button)) = queue.pop_front() {
            let prev_sequence = mapping.get(&value);
            let new_value = button.apply(value);
            if new_value.to_string().len() as u8 > digits_limit {
                continue;
            }
            match mapping.get(&new_value) {
                None => {
                    let mut new_seq = prev_sequence.map_or(vec![], |p| p.clone());
                    new_seq.push(button);
                    mapping.insert(new_value, new_seq);
                    buttons
                        .iter()
                        .for_each(|b| queue.push_back((new_value, b.clone())));
                }
                Some(old_seq) => {
                    let mut new_seq = prev_sequence.map_or(vec![], |p| p.clone());
                    if old_seq.len() - 1 > new_seq.len() {
                        new_seq.push(button);
                        mapping.insert(new_value, new_seq);
                        buttons
                            .iter()
                            .for_each(|b| queue.push_back((new_value, b.clone())));
                    }
                }
            }
        }
    }
    mapping
}
fn print_combinations(combinations: &Option<HashMap<u32, Vec<Button>>>) {
    match combinations {
        Some(result) => {
            println!("\nGot results:");
            let mut sorted: Vec<_> = result.iter().collect();
            sorted.sort_by_key(|(k, _)| *k);
            for (v, seq) in sorted {
                if seq.is_empty() {
                    println!("\t{}: (no buttons pushed)", v)
                } else {
                    println!("\t{}: {:?}", v, seq);
                }
            }
        }
        None => {
            println!("\nHave not gotten any results");
        }
    }
}
fn get_total(combinations: Option<HashMap<u32, Vec<Button>>>) -> u32 {
    combinations
        .map(|c| c.iter().fold(0, |acc, (k, _)| acc + k))
        .or(Some(0))
        .unwrap()
}
fn map_sequences(sequences: &Vec<Vec<Button>>) -> HashMap<u32, Vec<Button>> {
    let mut mapping: HashMap<u32, Vec<Button>> = HashMap::new();
    mapping.insert(0, vec![]);
    for seq in sequences {
        let value = calculate_result(seq);
        let existing = mapping.entry(value).or_insert(seq.clone());
        if existing.len() > seq.len() {
            mapping.insert(value, seq.clone());
        }
    }
    mapping
}
fn solve_part1(button_set: Vec<Button>, num_presses: u8) -> Option<HashMap<u32, Vec<Button>>> {
    permutate_times(&button_set, num_presses)
        .as_ref()
        .map(map_sequences)
}
fn solve_part2(buttons_set: Vec<Button>) -> Option<HashMap<u32, Vec<Button>>> {
    Some(permutate_digits_bfs(&buttons_set, 4))
}
fn main() {
    let args = Args::parse();
    match read_input(&args.input) {
        Ok(buttons) => {
            println!("Got input");
            buttons.iter().for_each(|b| print!("{} ", b));
            if args.part2 {
                let solution = solve_part2(buttons);
                print_combinations(&solution);
                let total = get_total(solution);
                println!("Total: {}", total);
            } else {
                let solution = solve_part1(buttons, 3);
                print_combinations(&solution);
                let total = get_total(solution);
                println!("Total: {}", total);
            }
        }
        Err(e) => {
            eprintln!("{}", e);
            exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::{
        calculate_result, get_total, permutate_times, read_input, solve_part1, solve_part2, Button,
        BKSP, OCT,
    };

    #[test]
    fn test_button_display() {
        let button = Button::V(5);
        assert_eq!(button.to_string(), String::from("[5]"));
        let button = Button::M(5);
        assert_eq!(button.to_string(), String::from("[*5]"));
        let button = Button::D(5);
        assert_eq!(button.to_string(), String::from("[/5]"));
        let button = Button::R(0, 5);
        assert_eq!(button.to_string(), String::from("[0->5]"));
        let button = Button::O;
        assert_eq!(button.to_string(), format!("[{}]", OCT));
        let button = Button::B;
        assert_eq!(button.to_string(), format!("[{}]", BKSP));
    }
    #[test]
    fn test_button_parse() {
        let result = Button::from_str("[5]");
        assert_eq!(Ok(Button::V(5)), result);
        assert_eq!(Ok(Button::V(5)), Button::from_str(" [5] "));
        assert_eq!(Ok(Button::V(0)), Button::from_str(" [ 0 ] "));
        // Should not permit digit numbers larger than 1 digit
        assert!(Button::from_str(" [ 10 ] ").is_err());
        assert!(Button::from_str("[ /0]").is_err());
        assert!(Button::from_str("[/0]").is_err());
        assert_eq!(Ok(Button::D(5)), Button::from_str(" [/5] "));
        assert_eq!(Ok(Button::M(5)), Button::from_str("[*5]"));
        assert_eq!(Ok(Button::R(0, 5)), Button::from_str("[0 -> 5]"));
        assert_eq!(Ok(Button::R(1, 7)), Button::from_str("[1->7]"));
        assert_eq!(Ok(Button::O), Button::from_str("[oct]"));
        assert_eq!(
            Ok(Button::O),
            Button::from_str(format!("[{}]", OCT).as_str())
        );
        assert_eq!(
            Ok(Button::B),
            Button::from_str(format!("[{}]", BKSP).as_str())
        );
    }
    #[test]
    fn test_permutate_times_1() {
        let buttons = vec![Button::V(1), Button::V(2), Button::M(3)];
        let result = permutate_times(&buttons, 0);
        assert!(result.is_none());
        let result = permutate_times(&buttons, 1);
        assert!(result.is_some());
        let result = result.expect("should be some");
        assert_eq!(result.len(), 3);
    }
    #[test]
    fn test_permutate_times_2() {
        let mut buttons = vec![Button::V(1), Button::V(2)];
        let result = permutate_times(&buttons, 2);
        assert!(result.is_some());
        let result = result.expect("should be some");
        assert_eq!(result.len(), 6);
        buttons.push(Button::M(3));
        let result = permutate_times(&buttons, 2);
        assert!(result.is_some());
        let result = result.expect("should be some");
        assert_eq!(result.len(), 12);
        buttons.push(Button::R(2, 4));
        let result = permutate_times(&buttons, 2);
        assert!(result.is_some());
        let result = result.expect("should be some");
        assert_eq!(result.len(), 20);
    }
    #[test]
    fn test_permutate_times_3() {
        let mut buttons = vec![Button::V(1), Button::V(2)];
        let result = permutate_times(&buttons, 3);
        assert!(result.is_some());
        let result = result.expect("should be some");
        assert_eq!(result.len(), 18);
        buttons.push(Button::M(3));
        let result = permutate_times(&buttons, 3);
        assert!(result.is_some());
        let result = result.expect("should be some");
        assert_eq!(result.len(), 48);
    }
    #[test]
    fn test_button_apply() {
        assert_eq!(Button::V(1).apply(1), 11);
        assert_eq!(Button::V(1).apply(0), 1);
        assert_eq!(Button::V(5).apply(1), 15);
        assert_eq!(Button::D(2).apply(8), 4);
        assert_eq!(Button::M(2).apply(8), 16);
        assert_eq!(Button::R(1, 2).apply(16), 26);
        assert_eq!(Button::B.apply(26), 2);
        assert_eq!(Button::O.apply(8), 10);
    }
    #[test]
    fn test_calculate_result() {
        let sequence = vec![
            Button::V(4),
            Button::M(2),
            Button::V(1),
            Button::D(9),
            Button::O,
            Button::B,
        ];
        let result = calculate_result(&sequence);
        assert_eq!(result, 1);
    }
    #[test]
    fn test_input_part_1() {
        let buttons = read_input("../test_input.txt").expect("input exists and can be parsed");
        let result = solve_part1(buttons, 3)
            .expect("solution should exist")
            .iter()
            .fold(0, |acc, (k, _)| acc + k);
        assert_eq!(result, 4268);
    }
    #[test]
    fn test_get_total() {
        let buttons = read_input("../test_input.txt").expect("input exists and can be parsed");
        let result = solve_part1(buttons, 3);
        assert!(result.is_some());
        let total = get_total(result);
        assert_eq!(total, 4268);
        assert_eq!(get_total(None), 0);
    }
    #[test]
    fn test_input_part_2() {
        let buttons = read_input("../test_input.txt").expect("input exists and can be parsed");
        let result = get_total(solve_part2(buttons));
        assert_eq!(result, 35332647);
    }
}
