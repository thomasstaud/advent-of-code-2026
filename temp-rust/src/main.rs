use std::fs;
use std::collections::HashMap;

type Pos = (i32, i32);

struct Group {
    starts: Vec<Pos>,
    goals: Vec<Pos>,
    edges: HashMap<Pos, Vec<Pos>>
}

impl Group {
    fn parse(string: &str) -> Self {
        let starts = Vec::new();
        let goals = Vec::new();
        let edges = HashMap::new();

        let cols = string.find('\n').unwrap() + 1; // add one for newline char
        let rows = string.len() / cols;

        let mut copy = String::new();
        for y in 0..rows {
            for x in 0..cols {
                copy.push(string.chars().nth(y * cols + x).unwrap());
            }
        }
        println!("{copy}");

        Self { starts, goals, edges }
    }
}

fn main() {
    let file = fs::read_to_string("../input/day-10/example-1.txt").unwrap();
    let groups: Vec<Group> = file.split("\n\n").map(Group::parse).collect();
}