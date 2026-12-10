use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs;

fn main() {
    let file = fs::read_to_string("../input/day-10/example.txt").unwrap();
    let groups: Vec<Group> = file.split("\r\n\r\n").map(Group::parse).collect();

    let part_one: usize = groups.iter().map(Group::min_instruction_count).product();
    println!("--- Part One ---\n{part_one}");

    let part_two: usize = groups.iter().map(Group::min_broadcast_count).product();
    println!("--- Part Two ---\n{part_two}");
}

type Pos = (i32, i32);

struct Group {
    starts: Vec<Pos>,
    goals: Vec<Pos>,
    edges: HashMap<Pos, Vec<Pos>>,
}

impl Group {
    fn min_instruction_count(&self) -> usize {
        self.starts
            .iter()
            .map(|p: &Pos| self.shortest_dijkstra(*p).unwrap())
            .sum()
    }

    fn min_broadcast_count(&self) -> usize {
        self.broadcast_bruteforce(self.starts.clone(), 0, std::usize::MAX)
    }

    fn broadcast_bruteforce(
        &self,
        robots: Vec<Pos>,
        instructions: usize,
        mut optimum: usize,
    ) -> usize {
        if instructions + self.estimate_lower_bound(&robots) > optimum {
            return optimum;
        }

        if self.valid_position(&robots) {
            return instructions;
        }

        // only recurse if something actually happens
        optimum = self
            .move_robots(&robots, 1, 0)
            .and_then(|r| Some(self.broadcast_bruteforce(r, instructions + 1, optimum)))
            .unwrap_or(optimum);
        optimum = self
            .move_robots(&robots, 0, 1)
            .and_then(|r| Some(self.broadcast_bruteforce(r, instructions + 1, optimum)))
            .unwrap_or(optimum);
        optimum = self
            .move_robots(&robots, -1, 0)
            .and_then(|r| Some(self.broadcast_bruteforce(r, instructions + 1, optimum)))
            .unwrap_or(optimum);
        optimum = self
            .move_robots(&robots, 0, -1)
            .and_then(|r| Some(self.broadcast_bruteforce(r, instructions + 1, optimum)))
            .unwrap_or(optimum);

        optimum
    }

    // returns None if no robot can move in that direction
    fn move_robots(&self, robots: &Vec<Pos>, delta_y: i32, delta_x: i32) -> Option<Vec<Pos>> {
        let mut moved = false;

        // try moving all robots
        let mut result = Vec::new();
        for (y, x) in robots {
            let pos = (*y + delta_y, *x + delta_x);
            if self.edges.contains_key(&pos) {
                result.push(pos);
                moved = true;
            }
        }

        if moved {
            return Some(result);
        } else {
            return None;
        }
    }

    fn valid_position(&self, robots: &Vec<Pos>) -> bool {
        robots.iter().all(|p| self.edges.contains_key(p))
    }

    // the longest direct path to the goal is a valid lower bound
    fn estimate_lower_bound(&self, robots: &Vec<Pos>) -> usize {
        robots
            .iter()
            .map(|p: &Pos| self.shortest_dijkstra(*p).unwrap())
            .max()
            .expect("shit is actually so fucked rn")
    }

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
                group.parse_tile(y as i32, x as i32, c);
            })
        });

        group
    }

    fn parse_tile(&mut self, y: i32, x: i32, c: char) {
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
}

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
