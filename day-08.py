import math

file = open("input/day-08/input.txt")
seed = file.readline().split(" ")[1].strip()
start = int(file.readline().split(" ")[2].strip())
length = int(file.readline().split(" ")[2].strip())

def iteration_from_index(i):
    return math.ceil(-0.5 + math.sqrt(0.25 + 2 * (i - len(seed))))

def size_at(n):
    return len(seed) + int(n * (n + 1)/2)

def source_index(n, i):
    local_index = i - size_at(n-1)
    assert local_index <= n
    reverse_index = n - local_index + 1
    return n + reverse_index - 1

def find_password():
    password = ""
    for i in range(length):
        x = start + i
        while x > len(seed):
            m = iteration_from_index(x)
            x = source_index(m, x)
        password += seed[x-1]
    return password

print("--- Part One ---")
print(find_password())

start += 100_000_000_000_000
print("--- Part Two ---")
print(find_password())
