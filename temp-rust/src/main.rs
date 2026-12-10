use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs;

type Pos = (usize, usize);

#[derive(Copy, Clone, Eq, PartialEq)]
struct State {
    cost: usize,
    pos: Pos,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.cost.cmp(&self.cost).then(other.pos.cmp(&self.pos))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        return Some(self.cmp(other));
    }
}

struct Group {
    starts: Vec<Pos>,
    goals: Vec<Pos>,
    edges: HashMap<Pos, Vec<Pos>>,
}

impl Group {
    // find the shortest path to any node in goals
    fn shortest_dijkstra(&self, start: Pos) -> Option<usize> {
        let mut visited = HashSet::new();
        let mut queue = BinaryHeap::new();
        queue.push(State {
            cost: 0,
            pos: start,
        });

        while let Some(State { cost, pos }) = queue.pop() {
            if self.goals.contains(&pos) {
                return Some(cost);
            }

            if visited.contains(&pos) {
                continue;
            }

            visited.insert(pos);
            for neighbor in self.edges.get(&pos).unwrap() {
                if visited.contains(neighbor) {
                    continue;
                }

                queue.push(State {
                    cost: cost + 1,
                    pos: *neighbor,
                });
            }
        }

        None
    }

    fn min_instruction_count(&self) -> usize {
        self.starts
            .iter()
            .map(|p: &Pos| self.shortest_dijkstra(*p).unwrap())
            .sum()
    }

    fn parse_tile(&mut self, y: usize, x: usize, c: char) {
        if c == '#' {
            return;
        }
        if c == '@' {
            self.starts.push((y, x));
        }
        if c == 'S' {
            self.goals.push((y, x));
        }

        // add edges (up and left)
        let mut new_edges = Vec::new();
        if self.edges.contains_key(&(y - 1, x)) {
            self.edges.get_mut(&(y - 1, x)).unwrap().push((y, x));
            new_edges.push((y - 1, x));
        }
        if self.edges.contains_key(&(y, x - 1)) {
            self.edges.get_mut(&(y, x - 1)).unwrap().push((y, x));
            new_edges.push((y, x - 1));
        }
        self.edges.insert((y, x), new_edges);
    }

    fn parse(string: &str) -> Self {
        let starts = Vec::new();
        let goals = Vec::new();
        let edges = HashMap::new();

        let mut group = Self {
            starts,
            goals,
            edges,
        };

        string.lines().enumerate().for_each(|(y, line)| {
            line.chars().enumerate().for_each(|(x, c)| {
                group.parse_tile(y, x, c);
            })
        });

        group
    }
}

fn main() {
    let file = fs::read_to_string("../input/day-10/input.txt").unwrap();
    let groups: Vec<Group> = file.split("\r\n\r\n").map(Group::parse).collect();
    let result: usize = groups.iter().map(Group::min_instruction_count).product();

    println!("--- Part One ---\n{result}");
}
