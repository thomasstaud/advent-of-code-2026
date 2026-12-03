#include <stdio.h>
#include <stdlib.h>

int get_line_length(char* buffer) {
    int i = 0;
    while (buffer[i] != '\n') i++;
    return i;
}

int* parse_grid(FILE* f, int* side) {
    char line_buffer[256];
    int* grid = NULL;
    int row = 0;

    while(fgets(line_buffer, sizeof(line_buffer), f)) {
        // on the first line, allocate the grid
        if (grid == NULL) {
            *side = get_line_length(line_buffer);
            grid = calloc(*side * *side, sizeof(*grid));
        }

        // parse the line
        for (int col = 0; col < *side; col++) {
            grid[*side * row + col] = line_buffer[col] == '#';
        }

        row++;
    }
    
    return grid;
}

// count the squares with (row, col) as the top left corner
int orthogonal_squares(int* grid, int side, int row, int col) {
    if (!grid[row * side + col]) return 0;

    int max_coord = row > col ? row : col;
    int result = 0;

    // 'i' is the side length of the square we're checking
    for (int i = 1; i < side - max_coord; i++) {
        // now, check the three other corners
        if (!grid[row * side + col + i]) continue;
        if (!grid[(row + i) * side + col]) continue;
        if (!grid[(row + i) * side + col + i]) continue;
        result++;
    }

    return result;
}

// count the squares with (row, col) as the top left corner, allowing for rotation
int rotated_squares(int* grid, int side, int row, int col) {
    if (!grid[row * side + col]) return 0;

    int min_coord = row < col ? row : col;
    int result = 0;

    // 'i' is the manhattan side length of the square we're checking
    //      unlike before, we need to check if the corners are in bounds
    //  TODO: why row??
    for (int i = 1; i < side - row; i++) {
        // 'x' is the horizontal component of the rotated square side
        //      the vertical component is 'i - x'
        for (int x = 1; x < i; x++) {
            int y = i - x;
            // check if the tentative square is in bounds
            //  NOTE: row + x + y is somehow always in bounds
            if (col + x >= side || col - y < 0) continue;

            // now, check the three other corners
            if (!grid[(row + y) * side + col + x]) continue;
            if (!grid[(row + y + x) * side + col + x - y]) continue;
            if (!grid[(row + x) * side + col - y]) continue;
            result++;
        }
    }

    printf("(%d, %d): %d\n", row, col, result);

    return result;
}

int main() {
    FILE* f = fopen("input/day-03/example-4.txt", "r");

    int side;
    int* grid = parse_grid(f, &side);

    int orthogonal = 0;
    int rotated = 0;

    for (int row = 0; row < side-1; row++) {
        for (int col = 0; col < side-1; col++) {
            orthogonal += orthogonal_squares(grid, side, row, col);
            rotated += rotated_squares(grid, side, row, col);
        }
    }

    free(grid);
    fclose(f);

    printf("--- Part One ---\n%d\n", orthogonal);
    printf("--- Part Two ---\n%d more\n", rotated);
    return 0;
}
