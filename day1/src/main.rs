use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
   let file_content = File::open("input.txt").expect("Unable to open file");
   let file_content = BufReader::new(file_content);

   let mut calories = 0;
   let mut max_calories_1 = 0;
   let mut max_calories_2 = 0;
   let mut max_calories_3 = 0;

   for line in file_content.lines() {
        let line = line.expect("Unable to read line");

        if line == "" {
            // Not clear how to break ties
            if calories > max_calories_1 {
                max_calories_3 = max_calories_2;
                max_calories_2 = max_calories_1;
                max_calories_1 = calories;
            } else if calories > max_calories_2 {
                max_calories_3 = max_calories_2;
                max_calories_2 = calories;
            } else if calories > max_calories_3 {
                max_calories_3 = calories;
            }
            calories = 0;
        } else {
            calories += line.parse::<i32>().unwrap();
        }
   }

   println!("Result = {}", max_calories_1 + max_calories_2 + max_calories_3);
}
