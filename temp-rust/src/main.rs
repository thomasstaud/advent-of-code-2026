use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs;

fn main() {
    let file = fs::read_to_string("../input/day-10/input.txt").unwrap();
    let groups: Vec<Group> = file.split("\r\n\r\n").map(Group::parse).collect();

    let part_one: usize = groups.iter().map(Group::min_instruction_count).product();
    println!("--- Part One ---\n{part_one}");

    let part_two: usize = groups
        .iter()
        .map(Group::min_broadcast_count)
        .inspect(|c| println!("found optimal solution {c}"))
        .product();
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
            .enumerate()
            .map(|(i, p): (usize, &Pos)| {
                self.shortest_dijkstra(*p, *self.goals.get(i).unwrap())
                    .unwrap()
                    .0
            })
            .sum()
    }

    fn min_broadcast_count(&self) -> usize {
        self.broadcast_bruteforce(self.starts.clone(), vec![], 0, std::usize::MAX)
    }

    fn broadcast_bruteforce(
        &self,
        robots: Vec<Pos>,
        mut history: Vec<Vec<Pos>>,
        instructions: usize,
        mut optimum: usize,
    ) -> usize {
        if history.contains(&robots) {
            return optimum;
        }
        history.push(robots.clone());

        // self.print_state(&robots, instructions, optimum);

        // TODO: only run dijkstra once and store the results, should be easy enough
        let djikstra_results = robots.iter().enumerate().map(|(i, p): (usize, &Pos)| {
            self.shortest_dijkstra(*p, *self.goals.get(i).unwrap())
                .unwrap()
        });
        let lower_bound = djikstra_results
            .clone()
            .map(|(length, _)| length)
            .max()
            .unwrap();

        if instructions + lower_bound >= optimum {
            return optimum;
        }

        if self.valid_position(&robots) {
            println!("found a solution in {instructions} steps");
            return instructions;
        }

        // directions ordered depending on whether they are optimal for any robot in isolation
        let step_priority: Vec<Pos> = djikstra_results
            .map(|(_, step)| step)
            .chain([(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter())
            .collect();
        // deduplicate
        let mut steps: Vec<Pos> = Vec::new();
        for step in step_priority {
            if !steps.contains(&step) && step != (0, 0) {
                steps.push(step);
            }
        }

        // println!("{:?}", steps);
        for dir in steps {
            // only recurse if something actually happens
            optimum = self
                .move_robots(&robots, dir.0, dir.1)
                .and_then(|r| {
                    Some(self.broadcast_bruteforce(r, history.clone(), instructions + 1, optimum))
                })
                .unwrap_or(optimum);
        }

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
            } else {
                result.push((*y, *x));
            }
        }

        if moved {
            return Some(result);
        } else {
            return None;
        }
    }

    fn valid_position(&self, robots: &Vec<Pos>) -> bool {
        robots.iter().all(|p| self.goals.contains(p))
    }

    // returns the length of the shortest path to any node in goals AND _one_ optimal next step
    fn shortest_dijkstra(&self, start: Pos, goal: Pos) -> Option<(usize, Pos)> {
        if start == goal {
            return Some((0, (0, 0)));
        }

        let mut visited = HashSet::new();
        let mut queue = BinaryHeap::new();
        let mut costs: HashMap<&Pos, usize> = HashMap::new();

        queue.push(State { cost: 0, pos: goal });
        costs.insert(&goal, 0);

        while let Some(State { cost, pos }) = queue.pop() {
            if pos == start {
                // find the first (= previous) step and return
                for neighbor in self.edges.get(&pos).unwrap() {
                    if *costs.get(neighbor).unwrap_or(&cost) < cost {
                        return Some((cost, diff(pos, *neighbor)));
                    }
                }
                panic!("dijkstra is broken.");
            }

            if visited.contains(&pos) {
                continue;
            }

            visited.insert(pos);
            for neighbor in self.edges.get(&pos).unwrap() {
                if visited.contains(neighbor) {
                    continue;
                }

                if *costs.entry(neighbor).or_insert(cost + 1) > cost {
                    costs.insert(neighbor, cost + 1);
                    queue.push(State {
                        cost: cost + 1,
                        pos: *neighbor,
                    });
                }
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

    fn print_state(&self, robots: &Vec<Pos>, instructions: usize, optimum: usize) {
        let floor: Vec<&Pos> = self.edges.keys().collect();
        println!("Recursion depth: {instructions} ({optimum})");
        for y in 0..9 {
            let mut line = String::new();
            for x in 0..25 {
                line.push(if robots.contains(&(y, x)) {
                    '@'
                } else if self.goals.contains(&(y, x)) {
                    'S'
                } else if floor.contains(&&(y, x)) {
                    '.'
                } else {
                    '#'
                });
            }
            println!("{line}");
        }
    }
}

fn diff(from: Pos, to: Pos) -> Pos {
    (to.0 - from.0, to.1 - from.1)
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
