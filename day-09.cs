
// 8554666614 too low
// 8717989389 too high

class Program
{
    static int size = 0;
    static char[,] grid = new char[0, 0];
    static int finalLoopLength;

    static readonly char[] chars = ['-', '|', 'J', 'L', 'F', '7'];
    static readonly char[] downConnectors = ['F', '7', '|'];
    static readonly char[] rightConnectors = ['F', 'L', '-'];
    static readonly char[] upConnectors = ['L', 'J', '|'];
    static readonly char[] leftConnectors = ['7', 'J', '-'];

    enum Dir { N, W, S, E }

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
        Stack<ValueTuple<int, int>> stack = new();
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

                if (c == '#') finalLoopLength -= 1;
            }
            row++;
        }

        finalLoopLength += size * size;

        while (stack.Count > 0)
        {
            (int y, int x) = stack.Pop();
            if (grid[y, x] != '.') continue;

            TrivialHandle(y, x);

            if (grid[y, x] != '.') TryPushNeighbors(stack, y, x);
        }

        Console.WriteLine($"--- Part One ---\n{GetValue()}");

        for (int y = 0; y < size; y++)
        {
            for (int x = 0; x < size; x++)
            {
                if (grid[y, x] == '.') stack.Push((y, x));
            }
        }

        while (stack.Count > 0)
        {
            (int y, int x) = stack.Pop();
            if (grid[y, x] != '.') continue;

            TrivialHandle(y, x);
            if (grid[y, x] == '.') DualLoopHandle(y, x);

            if (grid[y, x] != '.') TryPushNeighbors(stack, y, x);
        }

        BruteForce();
        Console.WriteLine($"--- Part Two ---\n{GetValue()}");
    }

    static long GetValue()
    {
        long result = 0;
        for (int y = 0; y < size; y++)
        {
            for (int x = 0; x < size; x++)
            {
                int positionFactor = 1000 * x + y + 1;
                result += printCosts.GetValueOrDefault(grid[y, x], 0) * positionFactor;
            }
        }
        return result;
    }

    // check if we can immediately infer a tile
    static void TrivialHandle(int y, int x)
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
            grid[y, x] = 'J';
        else if (up == 1 && down == 1 || left == -1 && right == -1)
            grid[y, x] = '|';
        else if (up == 1 && right == 1 || left == -1 && down == -1)
            grid[y, x] = 'L';
        else if (left == 1 && down == 1 || up == -1 && right == -1)
            grid[y, x] = '7';
        else if (left == 1 && right == 1 || up == -1 && down == -1)
            grid[y, x] = '-';
        else if (down == 1 && right == 1 || up == -1 && left == -1)
            grid[y, x] = 'F';
    }

    // every time there's a decision between two pieces, check if one of them would cause an invalid state
    static void DualLoopHandle(int y, int x)
    {
        (char n, char w, char s, char e) = GetNeighbors(y, x);

        // ternary logic: connection...
        //  ...known: 1, ...impossible: -1, unknown: 0
        int up = n == '.' ? 0 : downConnectors.Contains(n) ? 1 : -1;
        int left = w == '.' ? 0 : rightConnectors.Contains(w) ? 1 : -1;
        int down = s == '.' ? 0 : upConnectors.Contains(s) ? 1 : -1;
        int right = e == '.' ? 0 : leftConnectors.Contains(e) ? 1 : -1;

        if (Math.Abs(up) + Math.Abs(left) + Math.Abs(down) + Math.Abs(right) != 2) return;

        if (up == 1 && left == -1)
            DualCheck(y, x, 'L', '|');
        else if (up == 1 && down == -1)
            DualCheck(y, x, 'L', 'J');
        else if (up == 1 && right == -1)
            DualCheck(y, x, 'J', '|');
        else if (left == 1 && up == -1)
            DualCheck(y, x, '7', '-');
        else if (left == 1 && down == -1)
            DualCheck(y, x, 'J', '-');
        else if (left == 1 && right == -1)
            DualCheck(y, x, '7', 'J');
        else if (down == 1 && up == -1)
            DualCheck(y, x, '7', 'F');
        else if (down == 1 && left == -1)
            DualCheck(y, x, 'F', '|');
        else if (down == 1 && right == -1)
            DualCheck(y, x, '7', '|');
        else if (right == 1 && up == -1)
            DualCheck(y, x, 'F', '-');
        else if (right == 1 && left == -1)
            DualCheck(y, x, 'L', 'F');
        else if (right == 1 && down == -1)
            DualCheck(y, x, 'L', '-');
    }

    // if c1 or c2 causes an invalid state, pick the other
    static void DualCheck(int y, int x, char c1, char c2)
    {
        // try the first option
        grid[y, x] = c1;
        if (ForcesInvalidState(y, x))
        {
            grid[y, x] = c2;
            return;
        }
        grid[y, x] = c2;
        if (ForcesInvalidState(y, x))
        {
            grid[y, x] = c1;
            return;
        }
        grid[y, x] = '.';
    }

    // this is kinda complex
    //  we take a snapshot of the grid, run the trivial handler and then check for invalid state
    static bool ForcesInvalidState(int startY, int startX)
    {
        char[,] snapshot = new char[size, size];
        Array.Copy(grid, snapshot, size * size);

        // 1. simulate with only trivial checks
        Stack<ValueTuple<int, int>> stack = new();
        TryPushNeighbors(stack, startY, startX);
        while (stack.Count > 0)
        {
            (int y, int x) = stack.Pop();
            if (grid[y, x] != '.') continue;

            TrivialHandle(y, x);
            if (grid[y, x] != '.') TryPushNeighbors(stack, y, x);
        }

        // 2. store result, undo changes and return
        bool result = IsInvalidState(startY, startX);
        Array.Copy(snapshot, grid, size * size);
        return result;
    }

    // returns whether there is an invalid (= too short) loop starting at (y, x)
    //  or just some fucked up path
    static bool IsInvalidState(int startY, int startX)
    {
        Dir dir = Dir.N; // where are we from?
        int y = startY, x = startX;
        int length = 0;
        do
        {
            if (!InBounds(y, x) || length == finalLoopLength) return true; // definitely invalid
            if (grid[y, x] == '.') return false; // it might be invalid, or maybe just incomplete
            (y, x, dir) = Next(y, x, dir, grid[y, x]);
            length++;
        } while (y != startY || x != startX);
        return length < finalLoopLength;
    }

    static (int, int, Dir) Next(int y, int x, Dir dir, char symbol)
    {
        return symbol switch
        {
            'F' => dir == Dir.E ? (y + 1, x, Dir.N) : (y, x + 1, Dir.W),
            'L' => dir == Dir.E ? (y - 1, x, Dir.S) : (y, x + 1, Dir.W),
            '7' => dir == Dir.W ? (y + 1, x, Dir.N) : (y, x - 1, Dir.E),
            'J' => dir == Dir.W ? (y - 1, x, Dir.S) : (y, x - 1, Dir.E),
            '|' => dir == Dir.S ? (y - 1, x, Dir.S) : (y + 1, x, Dir.N),
            '-' => dir == Dir.E ? (y, x - 1, Dir.E) : (y, x + 1, Dir.W),
            _ => (-1, -1, dir),
        };
    }

    static void TryPushNeighbors(Stack<ValueTuple<int, int>> stack, int y, int x)
    {
        TryPush(stack, y - 1, x);
        TryPush(stack, y, x + 1);
        TryPush(stack, y + 1, x);
        TryPush(stack, y, x - 1);
    }

    // pushes that position onto the stack IF it's in bounds AND damaged
    static void TryPush(Stack<ValueTuple<int, int>> stack, int y, int x)
    {
        if (InBounds(y, x) && grid[y, x] == '.')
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

    static bool InBounds(int y, int x)
    {
        return y >= 0 && y < size && x >= 0 && x < size;
    }

    static void PrintGrid()
    {
        for (int y = 0; y < size; y++)
        {
            string line = "";
            for (int x = 0; x < size; x++)
            {
                line += grid[y, x];
            }
            Console.WriteLine(line);
        }
    }

    // find the first damaged tile, try all possibilities and recurse
    static bool BruteForce()
    {
        char[,] snapshot = new char[size, size];
        Array.Copy(grid, snapshot, size * size);

        // step 1: collect all positions with damaged tiles
        for (int y = 0; y < size; y++)
        {
            for (int x = 0; x < size; x++)
            {
                if (grid[y, x] != '.') continue;

                // from this point, we simply solve
                foreach (char c in PossibleConnections(y, x))
                {
                    grid[y, x] = c;
                    BruteForceHandle();
                    if (!IsInvalidState(y, x))
                    {
                        if (BruteForce()) return true;
                    }
                    Array.Copy(snapshot, grid, size * size);
                }

                grid[y, x] = '.';
                return false;
            }
        }

        return true;
    }

    static void BruteForceHandle()
    {
        Stack<ValueTuple<int, int>> stack = new();

        for (int y = 0; y < size; y++)
        {
            for (int x = 0; x < size; x++)
            {
                if (grid[y, x] == '.') stack.Push((y, x));
            }
        }

        while (stack.Count > 0)
        {
            (int y, int x) = stack.Pop();
            if (grid[y, x] != '.') continue;

            TrivialHandle(y, x);
            if (grid[y, x] == '.') DualLoopHandle(y, x);

            if (grid[y, x] != '.') TryPushNeighbors(stack, y, x);
        }
    }

    static List<char> PossibleConnections(int y, int x)
    {
        (char n, char w, char s, char e) = GetNeighbors(y, x);

        // ternary logic: connection...
        //  ...known: 1, ...impossible: -1, unknown: 0
        int up = n == '.' ? 0 : downConnectors.Contains(n) ? 1 : -1;
        int left = w == '.' ? 0 : rightConnectors.Contains(w) ? 1 : -1;
        int down = s == '.' ? 0 : upConnectors.Contains(s) ? 1 : -1;
        int right = e == '.' ? 0 : leftConnectors.Contains(e) ? 1 : -1;

        List<char> result = [];
        if (up != -1 && left != -1)
            result.Add('J');
        if (up != -1 && down != -1)
            result.Add('|');
        if (up != -1 && right != -1)
            result.Add('L');
        if (left != -1 && down != -1)
            result.Add('7');
        if (left != -1 && right != -1)
            result.Add('-');
        if (down != -1 && right != -1)
            result.Add('F');

        return result;
    }
}
