file = io.open("input/day-02/input.txt", "r")
waypoints = { [0] = "r", "o", "y", "g", "b", "v" }

state = 0
distance = 0
index = {}
for k, v in pairs(waypoints) do
    index[v] = k
end

counts = {}
for i = 0, 5 do
    counts[i] = 0
end

while true do
    waypoint = index[file:read(1)]
    if waypoint == nil then break end

    -- part one
    delta = (waypoint - state) % 6
    if delta == 0 then delta = 6 end
    distance = distance + delta
    state = (state + delta) % 6

    -- part two
    counts[waypoint] = counts[waypoint] + 1
end

max_distance = 0
state = 0
for waypoint = 6, 1, -1 do
    c = counts[waypoint % 6]
    if c > 0 then
        -- before we're looping over a new waypoint, we have to move there
        transition = (waypoint - state) % 6
        if transition == 0 then transition = 6 end
        -- subtract one from the count for the transition
        loop = (c - 1) * 6
        max_distance = max_distance + transition + loop
        state = waypoint
    end
end

print("--- Part One ---")
print(distance)
print("--- Part Two ---")
print(max_distance)
