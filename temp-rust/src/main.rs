use std::fs;
use std::collections::HashMap;

type Pos = (usize, usize);

struct Group {
    starts: Vec<Pos>,
    goals: Vec<Pos>,
    edges: HashMap<Pos, Vec<Pos>>
}

impl Group {
    fn parse_tile(&mut self, y: usize, x: usize, c: char) {
        if c == '#' { return; }
        if c == '@' { self.starts.push((y, x)); }
        if c == 'S' { self.goals.push((y, x)); }

        // add edges (up and left)
        let mut new_edges = Vec::new();
        if self.edges.contains_key(&(y-1, x)) {
            self.edges.get_mut(&(y-1,x)).unwrap().push((y, x));
            new_edges.push((y-1,x));
        }
        if self.edges.contains_key(&(y, x-1)) {
            self.edges.get_mut(&(y,x-1)).unwrap().push((y, x));
            new_edges.push((y,x-1));
        }
        self.edges.insert((y, x), new_edges);
    }

    fn parse(string: &str) -> Self {
        let starts = Vec::new();
        let goals = Vec::new();
        let edges = HashMap::new();
        
        let mut group = Self { starts, goals, edges };

        string.lines().enumerate()
            .for_each(|(y, line)| line.chars().enumerate().for_each(|(x, c)| {
                group.parse_tile(y, x, c);
            }));
        
        group
    }
}

fn main() {
    let file = fs::read_to_string("../input/day-10/example-1.txt").unwrap();
    let groups: Vec<Group> = file.split("\n\n").map(Group::parse).collect();
}