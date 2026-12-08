use log::error;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Day 6 of advent calendar of code 2026",
    long_about = "Day 6 of advent calendar of code 2026. URL: https://adventofcode.com/2026/day/6"
)]
struct Args {
    #[arg(help = "")]
    file: String,
}
type Link = (u32, Vec<u32>);
fn parse_link(link: &str) -> Option<Link> {
    let mut link_chunk_iter = link.split("-");
    let fs = link_chunk_iter.next()?;
    let tos = link_chunk_iter.next()?;
    if !link_chunk_iter.next().is_none() {
        error!("failed to parse the link. Format should be 'x-y,z,...' where x, y and z are non-negative integers");
        return None;
    }
    let from: u32 = fs.parse::<u32>().ok()?;
    let directions: Vec<u32> = tos
        .split(",")
        .map(|d| d.parse::<u32>())
        .collect::<Result<_, _>>()
        .ok()?;
    Some((from, directions))
}

fn parse_input(file: &str) -> Result<HashMap<u32, Vec<u32>>, Box<dyn Error>> {
    let input = File::open(file)?;
    let links: Vec<String> = BufReader::new(input).lines().collect::<Result<_, _>>()?;
    links
        .into_iter()
        .map(|l| parse_link(&l).ok_or_else(|| format!("failed to parse link '{}'", l).into()))
        .collect::<Result<HashMap<_, _>, _>>()
}

fn normalize(input: HashMap<u32, Vec<u32>>) -> HashMap<u32, Vec<u32>> {
    // adds bidirectional links to the hash map graph representation
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();
    input.iter().for_each(|(k, v)| {
        v.iter().for_each(|n| {
            let forward = graph.entry(*k).or_insert(vec![]);
            forward.push(*n);
            let reverse = graph.entry(*n).or_insert(vec![]);
            reverse.push(*k);
        });
    });
    graph
}
fn peal(normalized_graph: HashMap<u32, Vec<u32>>) -> HashMap<u32, Vec<u32>> {
    // remove outer edge ( the one whic does not have all four links)
    let mut pealed = normalized_graph.clone();
    let outers = normalized_graph
        .iter()
        .filter(|(_, v)| v.len() < 4)
        .map(|(k, _)| *k)
        .collect::<Vec<u32>>();
    let outers_connections: HashSet<u32> = outers
        .iter()
        .filter_map(|g| normalized_graph.get(g))
        .flatten()
        .cloned()
        .collect();
    // remove outer layer
    outers.iter().for_each(|o| {
        pealed.remove(o);
    });
    // prune links to
    outers_connections.iter().for_each(|o| {
        if let Some(entry) = pealed.get(o) {
            let pruned: Vec<u32> = entry
                .iter()
                .filter(|j| !outers.contains(j))
                .cloned()
                .collect();
            pealed.insert(*o, pruned);
        }
    });
    //outers.iter().for_each(|o| {
    //    let node = normalized_graph.get(o);
    //    if let Some(n) = node {
    //        n.iter().for_each(|j| {
    //            let pruned_links: Vec<u32> = pealed
    //                .get(j)
    //                .map(|a| a.iter().cloned().filter(|i| i != o).collect())
    //                .unwrap_or(vec![]);
    //            pealed.insert(*j, pruned_links);
    //        });
    //    }
    //    pealed.remove(o);
    //});
    pealed
}
fn get_central_value(normalized: HashMap<u32, Vec<u32>>) -> Option<u32> {
    let mut pealed = normalized;
    while pealed.len() > 1 {
        pealed = peal(pealed);
    }
    if pealed.len() != 1 {
        error!("something went wrong. Pealed graph should have exactly 1 element, if the grid is square");
        return None;
    }
    pealed.keys().next().cloned()
}
fn main() {
    let args = Args::parse();
    match parse_input(&args.file) {
        Ok(input) => {
            println!("Normalized graph");
            let normalized = normalize(input);
            normalized
                .iter()
                .for_each(|(k, v)| println!("{}: {:?}", k, v));
            match get_central_value(normalized) {
                Some(s) => println!("Solution: {}", s),
                None => println!("Have not found any solutions"),
            }
        }
        Err(e) => {
            error!("failed to parse input. Error: {}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{normalize, parse_input, peal};

    #[test]
    fn test_input_e2e() {
        let input = parse_input("../test_input.txt");
        assert!(input.is_ok());
        let input = input.unwrap();
        let normalized = normalize(input);
        let pealed = peal(normalized);
        assert_eq!(pealed.len(), 1);
        let central = pealed.keys().next();
        assert!(central.is_some());
        let central = central.unwrap();
        assert_eq!(*central, 6);
        assert!(pealed.get(central).unwrap().is_empty());
    }
}
