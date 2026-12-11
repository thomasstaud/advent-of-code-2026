use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs;

fn main() {
    let file = fs::read_to_string("../input/day-10/input.txt").unwrap();
    let groups: Vec<Group> = file.split("\r\n\r\n").map(Group::parse).collect();

    let part_one: usize = groups
        .iter()
        .map(Group::min_instruction_count)
        .inspect(|c| println!("found optimal solution {c}"))
        .product();
    println!("--- Part One ---\n{part_one}");

    let part_two: usize = groups
        .iter()
        .zip([27, 28, 35, 72, 500].into_iter())
        .map(|(g, n)| g.min_broadcast_count(n))
        .inspect(|c| println!("found optimal solution {c}"))
        .product();
    println!("--- Part Two ---\n{part_two}");
}

type Pos = (i32, i32);

struct Group {
    starts: Vec<Pos>,
    goals: Vec<Pos>,
    edges: HashMap<Pos, Vec<Pos>>,
    costs: HashMap<Pos, usize>,
}

impl Group {
    fn min_instruction_count(&self) -> usize {
        self.starts.iter().map(|p| self.shortest_path_len(p)).sum()
    }

    fn min_broadcast_count(&self, upper_bound: usize) -> usize {
        self.broadcast_bruteforce(self.starts.clone(), vec![], 0, upper_bound)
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

        if instructions + self.lower_bound(&robots) >= optimum {
            return optimum;
        }

        if self.valid_position(&robots) {
            println!("found a solution in {instructions} steps");
            return instructions;
        }

        // directions ordered depending on whether they are optimal for any robot in isolation
        let step_priority: Vec<Pos> = robots
            .iter()
            .map(|p| self.optimal_next_step(p))
            .chain([(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter())
            .collect();
        // deduplicate
        let mut steps: Vec<Pos> = Vec::new();
        for step in step_priority {
            if !steps.contains(&step) && step != (0, 0) {
                steps.push(step);
            }
        }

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

    fn lower_bound(&self, robots: &Vec<Pos>) -> usize {
        robots
            .iter()
            .map(|p| self.shortest_path_len(p))
            .max()
            .unwrap()
    }

    fn valid_position(&self, robots: &Vec<Pos>) -> bool {
        robots.iter().all(|p| self.goals.contains(p))
    }

    fn shortest_path_len(&self, pos: &Pos) -> usize {
        *self.costs.get(pos).unwrap()
    }

    // returns an optimal step (there may be others)
    fn optimal_next_step(&self, pos: &Pos) -> Pos {
        let cost = *self.costs.get(pos).unwrap();
        if cost == 0 {
            return (0, 0);
        }

        for neighbor in self.edges.get(&pos).unwrap() {
            if *self.costs.get(neighbor).unwrap() < cost {
                return diff(pos, neighbor);
            }
        }

        self.print_state(&vec![*pos], 0, 0);
        panic!("pathfinding confusion");
    }

    fn compute_costs(&mut self) {
        let mut visited = HashSet::new();
        let mut queue = BinaryHeap::new();

        for goal in &self.goals {
            queue.push(State {
                cost: 0,
                pos: goal.clone(),
            });
            self.costs.insert(*goal, 0);
        }

        while let Some(State { cost, pos }) = queue.pop() {
            if visited.contains(&pos) {
                continue;
            }

            visited.insert(pos);
            for neighbor in self.edges.get(&pos).unwrap() {
                if visited.contains(neighbor) {
                    continue;
                }

                if *self.costs.entry(*neighbor).or_insert(cost + 1) > cost {
                    self.costs.insert(*neighbor, cost + 1);
                    queue.push(State {
                        cost: cost + 1,
                        pos: *neighbor,
                    });
                }
            }
        }
    }

    fn parse(string: &str) -> Self {
        let starts = Vec::new();
        let goals = Vec::new();
        let edges = HashMap::new();

        let mut group = Self {
            starts,
            goals,
            edges,
            costs: HashMap::new(),
        };

        string.lines().enumerate().for_each(|(y, line)| {
            line.chars().enumerate().for_each(|(x, c)| {
                group.parse_tile(y as i32, x as i32, c);
            })
        });

        group.compute_costs();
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

fn diff(from: &Pos, to: &Pos) -> Pos {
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
