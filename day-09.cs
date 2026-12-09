
class Program
{
    static int size = 0;
    static char[,] grid = null;

    static void Main()
    {   
        Stack<ValueTuple<int, int>> stack = new();

        int row = 0;
        foreach (string line in File.ReadLines("input/day-09/example-1.txt"))
        {
            if (size == 0) size = line.Length;
            grid ??= new char[size,size];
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
            char c = grid[y,x];
            if (c != '.') continue;
            
            (char top, char left, char bottom, char right) = GetNeighbors(y, x);

            // just check all 8 combinations
            //  add (damaged) neighbors to the stack

            Console.WriteLine(grid[y,x]);
        }
    }

    static (char, char, char, char) GetNeighbors(int y, int x)
    {
        char top = y > 0 ? grid[y-1,x] : '#';
        char left = x > 0 ? grid[y,x-1] : '#';
        char bottom = y < size-1 ? grid[y+1,x] : '#';
        char right = x < size-1 ? grid[y,x+1] : '#';

        return (top, left, bottom, right);
    }
}
