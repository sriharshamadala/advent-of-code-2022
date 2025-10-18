use std::fs::File;
use std::io::{BufRead, BufReader};

fn is_right_order(left: &str, right: &str) -> bool {
    let first_char_left = left.chars().next().unwrap();
    let first_char_right = right.chars().next().unwrap();

    match (first_char_left, first_char_right) {
        ('[', '[') => is_right_order(&left[1..(left.len() - 1)], &right[1..(right.len() - 1)]),
        ('[', _) => ,
        (_, '[') => ,
        (_, _) => ,
    }
}

fn main() {
    let file_content = File::open("input.txt").expect("Unable to open file");
    let file_content = BufReader::new(file_content);

    let mut line_iter = file_content.lines();
    let mut index: u32 = 1;
    let mut result = 0;

    loop {
        if let Some(temp) = line_iter.next() {
            if let Ok(input_line) = temp {
                let left = input_line;
                let right = line_iter.next().unwrap().unwrap();

                if is_right_order(&left, &right) {
                    result += index;
                }

            } else {
                println!("Unable to read line");
            }
        } else {
            println!("Reached the end of input");
            break;
        }
        
        index += 1;
    }

    println!("Result = {}", result);
}
