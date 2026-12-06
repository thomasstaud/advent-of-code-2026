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

// find the center one
//  - the count of nodes tells us the size of the square
//  - then we can start in a corner (two connections) and do a funny little dual traversion
const side = Math.sqrt(Object.keys(conns).length);
let monadic = Object.keys(conns).find((node) => conns[node].length == 2);
let dyadic = []
for (let i = 1; i < side/2; i++) {
    dyadic = conns[monadic].filter((n) => !dyadic.includes(n));
    monadic = conns[dyadic[0]].filter((n) => n != monadic && conns[dyadic[1]].includes(n))[0]; // find the shared neighbor
}

console.log(`--- Part One ---\n${monadic}`);
