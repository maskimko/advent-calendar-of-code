use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    version,
    about = "advent calendar task for Dec 2 2026",
    long_about = "URL: https://adventofcode.com/2026/day/2"
)]
struct Args {
    #[arg(short, long, help = "program to execute")]
    program: String,
    #[arg(short, help = "rearrange program for max distance")]
    rearrange: bool,
}
pub const PATTERN: &str = "roygbv";
fn travel(pattern: &str, program: &str) -> u32 {
    let mut counter: u32 = 0;
    let mut pointer = 0;
    let pattern_chars = pattern.to_owned().chars().collect::<Vec<char>>();
    for c in program.chars() {
        if !pattern.contains(c) {
            panic!("program contains unsupported command character {}", c);
        }
        pointer = (pointer + 1) % pattern.len();
        counter += 1;
        while c != pattern_chars[pointer] {
            pointer = (pointer + 1) % pattern.len();
            counter += 1;
        }
    }
    counter
}
fn rotate(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => {
            let mut out: String = chars.collect();
            out.push(first);
            out
        }
        None => String::new(),
    }
}
fn rearrange(pattern: &str, program: &str) -> String {
    let mut rearranged: Vec<char> = vec![];
    for far_c in rotate(pattern).chars().rev() {
        for c in program.chars() {
            if c == far_c {
                rearranged.push(c);
            }
        }
    }
    let rearranged_program: String = rearranged.iter().collect();
    rearranged_program
}

fn main() {
    let args = Args::parse();

    println!("Your program is: {}\n", args.program);
    let program: String;
    if args.rearrange {
        program = rearrange(PATTERN, &args.program);
        println!("Rearranged program: '{}'", program);
    } else {
        program = args.program;
    }
    let counter = travel(PATTERN, &program);
    println!("Traveled distance: {}", counter);
}

#[cfg(test)]
mod tests {
    use crate::rearrange;
    use crate::travel;
    use crate::PATTERN;
    #[test]
    fn roygbv() {
        let counter = travel(PATTERN, "roygbv");
        assert_eq!(counter, 11);
    }
    #[test]
    fn vbgyor() {
        let counter = travel(PATTERN, "vbgyor");
        assert_eq!(counter, 30);
    }
    #[test]
    fn vvvvvv() {
        let counter = travel(PATTERN, "vvvvvv");
        assert_eq!(counter, 35);
    }
    // withrearrange
    #[test]
    fn vrvbvg_rearrange() {
        let rearranged = rearrange(PATTERN, "vrvbvg");
        assert_eq!(rearranged, "rvvvbg".to_string());
        let counter = travel(PATTERN, &rearranged);
        assert_eq!(counter, 33);
    }
    #[test]
    fn groovyyoyo_rearrange() {
        let rearranged = rearrange(PATTERN, "groovyyoyo");
        let counter = travel(PATTERN, &rearranged);
        assert_eq!(counter, 55);
    }
    #[test]
    fn roygbvroygbvroygbv_rearrange() {
        let rearranged = rearrange(PATTERN, "roygbvroygbvroygbv");
        let counter = travel(PATTERN, &rearranged);
        assert_eq!(counter, 103);
    }
}
