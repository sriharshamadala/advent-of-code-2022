use std::fs::File;
use std::io::{BufRead, BufReader};

fn print_grid<T>(grid: &Vec<Vec<T>>) 
where
    T: core::fmt::Debug,
{
    println!("======================================");
    for row in grid {
        println!("{:?}", row);
    }
    println!("======================================");
}

fn mark_visible_trees_from_top(grid: &Vec<Vec<i32>>) -> Vec<Vec<bool>> {
    let mut result = vec![vec![false; grid[0].len()]; grid.len()];

    for col in 0..grid[0].len() {
        let mut max_height = -1;
        for row in 0..grid.len() {
            if grid[row][col] > max_height {
                max_height = grid[row][col];
                result[row][col] = true;
            }
        }
    }

    result
}

fn mark_visible_trees_from_bottom(grid: &Vec<Vec<i32>>) -> Vec<Vec<bool>> {
    let mut result = vec![vec![false; grid[0].len()]; grid.len()];

    for col in 0..grid[0].len() {
        let mut max_height = -1;
        // Search in reverse order
        for row in (0..grid.len()).rev() {
            if grid[row][col] > max_height {
                max_height = grid[row][col];
                result[row][col] = true;
            }
        }
    }

    result
}

fn mark_visible_trees_from_left(grid: &Vec<Vec<i32>>) -> Vec<Vec<bool>> {
    let mut result = vec![vec![false; grid[0].len()]; grid.len()];

    for row in 0..grid.len() {
        let mut max_height = -1;
        for col in 0..grid[0].len() {
            if grid[row][col] > max_height {
                max_height = grid[row][col];
                result[row][col] = true;
            }
        }
    }

    result
}

fn mark_visible_trees_from_right(grid: &Vec<Vec<i32>>) -> Vec<Vec<bool>> {
    let mut result = vec![vec![false; grid[0].len()]; grid.len()];

    for row in 0..grid.len() {
        let mut max_height = -1;
        // Search in reverse order
        for col in (0..grid[0].len()).rev() {
            if grid[row][col] > max_height {
                max_height = grid[row][col];
                result[row][col] = true;
            }
        }
    }

    result
}

fn accumulate_result(result_view1: Vec<Vec<bool>>, result_view2: Vec<Vec<bool>>) -> Vec<Vec<bool>> {
    let mut accumulated_result = result_view1;
    for row in 0..accumulated_result.len() {
        for col in 0..accumulated_result[0].len() {
            accumulated_result[row][col] = accumulated_result[row][col] || result_view2[row][col];
        }
    }

    accumulated_result
}

fn number_of_visible_trees(visibility_grid: &Vec<Vec<bool>>) -> i32 {
    let mut result = 0;
    for row in 0..visibility_grid.len() {
        for col in 0..visibility_grid[0].len() {
            if visibility_grid[row][col] {
                result += 1;
            }
        }
    }

    result
}

fn calculate_scenic_score(grid: &Vec<Vec<i32>>, row: usize, col: usize) -> i32 {
    let mut score_up = 0;
    let mut score_down = 0;
    let mut score_left = 0;
    let mut score_right = 0;

    // UP
    let height = grid[row][col];
    for row_index in (0..row).rev() {
            score_up += 1;
        if grid[row_index][col] >= height { break; }
    }

    // DOWN
    let height = grid[row][col];
    for row_index in (row + 1)..grid.len() {
        score_down += 1;
        if grid[row_index][col] >= height { break; }
    }

    // RIGHT
    let height = grid[row][col];
    for col_index in (col + 1)..grid[0].len() {
        score_right += 1;
        if grid[row][col_index] >= height { break; }
    }

    // LEFT
    let height = grid[row][col];
    for col_index in (0..col).rev() {
        score_left += 1;
        if grid[row][col_index] >= height { break; }
    }

    //println!("{} {} {} {}", score_up, score_down, score_left, score_right);
    score_up * score_down * score_left * score_right
}

fn main() {
    let file_content = File::open("input.txt").expect("Unable to open file");
    let file_content = BufReader::new(file_content);
    let mut grid: Vec<Vec<i32>> = Vec::new();

    // Populate the grid
    for line in file_content.lines() {
        let mut row:Vec<i32> = Vec::new();
        for num in line.unwrap().chars() {
            row.push(num.to_digit(10).unwrap() as i32);
        }
        grid.push(row);
    }


    /* Part 1
    //print_grid(&grid);

    let mut result = mark_visible_trees_from_top(&grid);
    //print_grid(&result);
    result = accumulate_result(result, mark_visible_trees_from_left(&grid));
    //print_grid(&result);
    result = accumulate_result(result, mark_visible_trees_from_bottom(&grid));
    //print_grid(&result);
    result = accumulate_result(result, mark_visible_trees_from_right(&grid));
    //print_grid(&result);

    println!("Result = {}", number_of_visible_trees(&result));
    */

    // Part 2
    // For debug only
    let mut scenic_scores = vec![vec![0; grid[0].len()]; grid.len()];
    let mut max_scenic_score = 0;

    for row in 0..grid.len() {
        for col in 0..grid[0].len() {
            let scenic_score = calculate_scenic_score(&grid, row, col);
            if scenic_score > max_scenic_score {
                max_scenic_score = scenic_score;
            }
            scenic_scores[row][col] = scenic_score;
        }
    }

    //print_grid(&scenic_scores);
    println!("Result = {}", max_scenic_score);
}
