use std::fs::read_to_string;

fn main() {
    let content = read_to_string("day3.txt").unwrap();
    let grid: Vec<_> = content
        .lines()
        .map(|line| line.chars().map(|ch| ch == '#').collect::<Vec<_>>())
        .collect();
    println!("part1={:?}", part1(&grid));
    println!("part2={:?}", part2(&grid));
}

fn part1(grid: &Vec<Vec<bool>>) -> usize {
    let mut squarecount = 0;
    for row in 0..grid.len() - 1 {
        for col in 0..grid[row].len() - 1 {
            if grid[row][col] {
                for size in 1..grid.len() - row.max(col) {
                    if grid[row][col + size]
                        && grid[row + size][col]
                        && grid[row + size][col + size]
                    {
                        squarecount += 1;
                    }
                }
            }
        }
    }
    squarecount
}

fn part2(grid: &Vec<Vec<bool>>) -> usize {
    let height = grid.len();
    let width = grid[0].len();
    let mut squarecount = 0;
    for row in 0..height - 1 {
        for col in 0..width - 1 {
            if grid[row][col] {
                for row_step in 0..(height - row).min(col + 1) {
                    for col_step in 1..(width - col).min(height - (row + row_step)) {
                        if grid[row + row_step][col + col_step]
                            && grid[row + col_step][col - row_step]
                            && grid[row + col_step + row_step][col + col_step - row_step]
                        {
                            squarecount += 1;
                        }
                    }
                }
            }
        }
    }
    squarecount
}
