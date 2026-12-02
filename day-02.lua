file = io.open("input/02/input.txt", "r")
waypoints = {
    ["r"] = 0,
    ["o"] = 1,
    ["y"] = 2,
    ["g"] = 3,
    ["b"] = 4,
    ["v"] = 5,
}
state = 0
distance = 0

while true do
    waypoint = file:read(1)
    if waypoints[waypoint] == nil then break end
    delta = (waypoints[waypoint] - state) % 6
    if delta == 0 then delta = 6 end
    distance = distance + delta
    state = (state + delta) % 6
end

print("--- Part One ---")
print(distance)
