import fs from "node:fs";

// parse connections
const conns = {}
fs.readFileSync("input/day-06/input.txt", "utf8").trim().split("\n").forEach((line) => {
    const parts = line.split('-');
    const src = parts[0]
    parts[1].trim().split(',').forEach((dst) => {
        if (!(src in conns)) conns[src] = []
        if (!(dst in conns)) conns[dst] = []
        conns[src].push(dst)
        conns[dst].push(src)
    })
})

function find_shared_neighbors(conns, n, m, not_this_one = undefined) {
    return conns[n].filter((x) => x != not_this_one && conns[m].includes(x))
}

// find the center one
//  - the count of nodes tells us the size of the square
//  - then we can start in a corner (two connections) and do a funny little dual traversion
const side = Math.sqrt(Object.keys(conns).length)
const center = (side - 1) / 2;
let monadic = Object.keys(conns).find((node) => conns[node].length == 2);
let dyadic = []
for (let i = 0; i < center; i++) {
    dyadic = conns[monadic].filter((n) => !dyadic.includes(n));
    monadic = find_shared_neighbors(conns, dyadic[0], dyadic[1], monadic)[0];
}
const central_node = monadic;


// PART TWO

const coords = {};
coords[central_node] = [0, 0];

// fill in the canonical coords until we have found all of the correct coords
// first step: assign cardinal directions somewhat arbitrarily
const queue = conns[central_node];
coords[queue[0]] = [1, 0];
let neighbor_1 = find_shared_neighbors(conns, queue[1], queue[0], central_node).length > 0;
coords[queue[1]] = neighbor_1 ? [0, 1] : [-1, 0];
let neighbor_2 = find_shared_neighbors(conns, queue[2], queue[0], central_node).length > 0;
coords[queue[2]] = neighbor_2 ? [0, -1] : [-1, 0];
coords[queue[3]] = neighbor_1 && neighbor_2 ? [-1, 0] : neighbor_1 ? [0, -1] : [0, 1];
// trust

let relevant = ["1", "2", "3", "7"].filter((r) => !(r in coords));
while (relevant.length > 0) {
    // go through the neighbors
    const node = queue.shift();
    const neighbors = Object.groupBy(conns[node], (n) => n in coords ? 'found' : 'new');
    if (!neighbors.new) continue;

    neighbors.new.forEach((n) => {
        queue.push(n);
        // -> TWO CASES:
        if (neighbors.found.length > 1) {
            // 1. there are multiple found nodes:
            //  - find the one opposite to n (=> no shared neighbor)
            //  - now it's easy to find the coords for n
            const f = neighbors.found.filter((f) => find_shared_neighbors(conns, n, f, node).length == 0);
            coords[n] = [2 * coords[node][0] - coords[f][0], 2 * coords[node][1] - coords[f][1]];
        } else {
            // 2. there's just one found node:
            //  - if it is opposite to n, see 1.
            //  - otherwise, the shared neighbor *must* already have coords, so we can infer those of n
            const f = neighbors.found[0];
            const shared_neighbor = find_shared_neighbors(conns, n, f, node);
            if (shared_neighbor.length == 0) {
                coords[n] = [2 * coords[node][0] - coords[f][0], 2 * coords[node][1] - coords[f][1]];
            } else {
                const m = shared_neighbor[0];
                if (coords[node][0] == coords[f][0]) {
                    coords[n] = [coords[m][0], coords[node][1]];
                } else {
                    coords[n] = [coords[node][0], coords[m][1]];
                }
            }
        }
    })
    relevant = relevant.filter((r) => !(r in coords));
}

// now, we can transform the coords for the relevant nodes
const config = {"1": [47, 30], "2": [29, 59], "3": [26, 35]};
// man, i wish i was using vectors here. jk array juggling is cool actually

// find translation
const trans = [config["1"][0] - coords["1"][0], config["1"][1] - coords["1"][1]];

// find rotation
const target_delta = [config["2"][0] - config["1"][0], config["2"][1] - config["1"][1]];
let actual_delta = [coords["2"][0] + trans[0] - config["1"][0], coords["2"][1] + trans[1] - config["1"][1]];
const turn = Math.abs(target_delta[0]) != Math.abs(actual_delta[0])
if (turn) actual_delta.reverse();
const flip = [actual_delta[0] != target_delta[0], actual_delta[1] != target_delta[1]];

function convert_pos(pos, trans, turn, flip) {
    let target = [pos[0] + trans[0], pos[1] + trans[1]];
    let delta = [target[0] - config["1"][0], target[1] - config["1"][1]];
    if (turn) delta.reverse();
    if (flip[0]) delta[0] *= -1;
    if (flip[1]) delta[1] *= -1;
    return [config["1"][0] + delta[0], config["1"][1] + delta[1]];
}

// find target
const target = convert_pos(coords["2026"], trans, turn, flip);

console.log(`--- Part One ---\n${central_node}`);
console.log(`--- Part Two ---\n${target.join(",")}`);
