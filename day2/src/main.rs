use std::fs::File;
use std::io::{BufRead, BufReader};

// This function is used to solve part 1.
fn calculate_score_1(villian_choice:char, hero_choice:char) -> u32 {
    match (villian_choice, hero_choice) {
        ('A', 'X') => 4,
        ('B', 'X') => 1,
        ('C', 'X') => 7,
        ('A', 'Y') => 8,
        ('B', 'Y') => 5,
        ('C', 'Y') => 2,
        ('A', 'Z') => 3,
        ('B', 'Z') => 9,
        ('C', 'Z') => 6,
        _ => 0
    }
}

// This function is used to solve part 2.
fn calculate_score_2(villian_choice:char, hero_choice:char) -> u32 {
    match (villian_choice, hero_choice) {
        ('A', 'X') => 3,
        ('B', 'X') => 1,
        ('C', 'X') => 2,
        ('A', 'Y') => 4,
        ('B', 'Y') => 5,
        ('C', 'Y') => 6,
        ('A', 'Z') => 8,
        ('B', 'Z') => 9,
        ('C', 'Z') => 7,
        _ => 0
    }
}

fn main() {
   let file_content = File::open("input.txt").expect("Unable to open file");
   let file_content = BufReader::new(file_content);

   let mut total_score = 0;
   for line in file_content.lines() {
        let villian_choice = line.as_ref().expect("Unable to read line").chars().nth(0).unwrap();
        let hero_choice = line.as_ref().expect("Unable to read line").chars().nth(2).unwrap();
        total_score += calculate_score_2(villian_choice, hero_choice);
   }

   println!("Total score = {}", total_score);
}