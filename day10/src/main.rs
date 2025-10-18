use std::fs::File;
use std::io::{BufRead, BufReader};
use regex::Regex;

fn main() {
    let file_content = File::open("input.txt").expect("Unable to open file");
    let file_content = BufReader::new(file_content);
    let re_addx = Regex::new(r"^addx (-?\d+)$").unwrap();
    let re_noop = Regex::new(r"^noop$").unwrap();
    let mut x = vec![1];
    //let mut cycle_count = 1;

    for line in file_content.lines() {
        let line = line.expect("Unable to read line");
        if let Some(cap) = re_addx.captures(&line) {
            let mut temp = (x.last().unwrap()).clone();
            x.push(temp);
            temp += cap[1].parse::<i32>().unwrap();
            x.push(temp);
        } else {
            if let Some(_cap) = re_noop.captures(&line) {
                let temp = x.last().unwrap();
                x.push(temp.clone());
            } else {
                unreachable!();
            }
        }
    }

    // The reason we use x[19] for x during 20th cycle is that we chose to store the value of x at the end of each cycle.
    let signal_strength = x[19] * 20 + x[59] * 60 + x[99] * 100 + x[139] * 140 + x[179] * 180 + x[219] * 220;
    println!("Signal Strength = {}", signal_strength);

    // Part 2
    let mut screen = vec![vec!['.'; 40]; 6];
    let mut curr_pixel: i32= 0;
    let mut row = 0;
    for value in x {
        // CRT matches the 3 pixel wide sprite
        if (curr_pixel >= (value - 1)) && (curr_pixel <= (value + 1)) {
            screen[row][curr_pixel as usize] = '#';
        }
        curr_pixel += 1;
        
        // Move to the next row
        if curr_pixel >= 40 {
            row += 1;
            curr_pixel -= 40;
        }
    }

    for row in 0..screen.len() {
        for col in 0..screen[0].len() {
            print!("{}", screen[row][col]);
        }
        println!("");
    }
}
