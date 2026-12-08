file = open("input/day-08/input.txt")
seed = file.readline().split(" ")[1].strip()
start = int(file.readline().split(" ")[2].strip())
length = int(file.readline().split(" ")[2].strip())

word = seed
i = 1
while (len(word) < start + length):
    batch = word[i-1:2*i-1]
    word += batch[::-1]
    i += 1

print("--- Part One ---")
print(word[start-1:start+length-1])
