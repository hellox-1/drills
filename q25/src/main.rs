fn main() {
    let grid = [
        [1, 2, 3],
        [4, 5, 6],
        [7, 8, 9],
    ];

    let target = 5;

    'search: for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            if grid[row][col] == target {
                println!("Found at row {}, column {}", row, col);
                break 'search;
            }
        }
    }
}
