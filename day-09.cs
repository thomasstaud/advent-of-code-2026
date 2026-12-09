
class Program
{
    static int size = 0;
    static char[,] grid = new char[0, 0];

    static readonly Stack<ValueTuple<int, int>> stack = new();

    static readonly char[] downConnectors = ['F', '7', '|'];
    static readonly char[] rightConnectors = ['F', 'L', '-'];
    static readonly char[] upConnectors = ['L', 'J', '|'];
    static readonly char[] leftConnectors = ['7', 'J', '-'];

    static readonly Dictionary<char, int> printCosts = new()
    {
        { '|', 2 },
        { '-', 3 },
        { 'F', 5 },
        { '7', 7 },
        { 'L', 11 },
        { 'J', 13 },
    };

    static void Main()
    {

        int row = 0;
        foreach (string line in File.ReadLines("input/day-09/input.txt"))
        {
            if (size == 0) size = line.Length;
            if (grid.Length == 0) grid = new char[size, size];
            int col = 0;
            foreach (char c in line)
            {
                grid[row, col] = c;
                stack.Push((row, col));
                col++;
            }
            row++;
        }

        while (stack.Count > 0)
        {
            (int y, int x) = stack.Pop();
            if (grid[y, x] == '.') Handle(y, x);
        }

        Console.WriteLine($"--- Part One ---\n{GetValue()}");
    }

    static long GetValue()
    {
        long result = 0;
        for (int row = 0; row < size; row++)
        {
            for (int col = 0; col < size; col++)
            {
                int positionFactor = 1000 * col + row + 1;
                result += printCosts.GetValueOrDefault(grid[row, col], 0) * positionFactor;
            }
        }
        return result;
    }

    static void Handle(int y, int x)
    {
        (char n, char w, char s, char e) = GetNeighbors(y, x);

        // ternary logic: connection...
        //  ...known: 1, ...impossible: -1, unknown: 0
        int up = n == '.' ? 0 : downConnectors.Contains(n) ? 1 : -1;
        int left = w == '.' ? 0 : rightConnectors.Contains(w) ? 1 : -1;
        int down = s == '.' ? 0 : upConnectors.Contains(s) ? 1 : -1;
        int right = e == '.' ? 0 : leftConnectors.Contains(e) ? 1 : -1;

        // if two directions are known, the current tile can be inferred
        //  and the OTHER neighboring tiles pushed to the stack (if they're damaged)
        if (up == 1 && left == 1 || down == -1 && right == -1)
        {
            grid[y, x] = 'J';
            TryPushNeighbors(y, x);
        }
        else if (up == 1 && down == 1 || left == -1 && right == -1)
        {
            grid[y, x] = '|';
            TryPushNeighbors(y, x);
        }
        else if (up == 1 && right == 1 || left == -1 && down == -1)
        {
            grid[y, x] = 'L';
            TryPushNeighbors(y, x);
        }
        else if (left == 1 && down == 1 || up == -1 && right == -1)
        {
            grid[y, x] = '7';
            TryPushNeighbors(y, x);
        }
        else if (left == 1 && right == 1 || up == -1 && down == -1)
        {
            grid[y, x] = '-';
            TryPushNeighbors(y, x);
        }
        else if (down == 1 && right == 1 || up == -1 && left == -1)
        {
            grid[y, x] = 'F';
            TryPushNeighbors(y, x);
        }
    }

    static void TryPushNeighbors(int y, int x)
    {
        TryPush(y - 1, x);
        TryPush(y, x + 1);
        TryPush(y + 1, x);
        TryPush(y, x - 1);
    }

    // pushes that position onto the stack IF it's in bounds AND damaged
    static void TryPush(int y, int x)
    {
        if (y >= 0 && y < size && x >= 0 && x < size && grid[y, x] == '.')
            stack.Push((y, x));
    }

    static (char, char, char, char) GetNeighbors(int y, int x)
    {
        char n = y > 0 ? grid[y - 1, x] : '#';
        char w = x > 0 ? grid[y, x - 1] : '#';
        char s = y < size - 1 ? grid[y + 1, x] : '#';
        char e = x < size - 1 ? grid[y, x + 1] : '#';

        return (n, w, s, e);
    }

    static void PrintGrid()
    {
        for (int row = 0; row < size; row++)
        {
            string line = "";
            for (int col = 0; col < size; col++)
            {
                line += grid[row, col];
            }
            Console.WriteLine(line);
        }
    }
}
