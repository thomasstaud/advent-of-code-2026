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
int check_squares(int* grid, int side, int row, int col) {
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

int main() {
    FILE* f = fopen("input/day-03/input.txt", "r");

    int side;
    int* grid = parse_grid(f, &side);

    int total = 0;
    for (int row = 0; row < side-1; row++) {
        for (int col = 0; col < side-1; col++) {
            total += check_squares(grid, side, row, col);
        }
    }

    free(grid);
    fclose(f);

    printf("--- Part One ---\n%d\n", total);
    return 0;
}
