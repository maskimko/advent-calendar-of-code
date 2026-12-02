use clap::Parser;
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    program: String,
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

fn main() {
    let args = Args::parse();

    println!("Your program is: {}\n", args.program);
    let counter = travel(PATTERN, &args.program);
    println!("Traveled distance: {}", counter);
}

#[cfg(test)]
mod tests {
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
}
