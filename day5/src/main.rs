use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::VecDeque;
use regex::Regex;

fn print_stacks(stacks: &Vec<VecDeque<char>>) {
    println!("==========================================");
    for stack in stacks {
        println!("{:?}", stack);
    }
    println!("==========================================");
}

// Have to account for stack numbers being zero vs one-indexed
fn perform_move_9000(mut stacks: Vec<VecDeque<char>>, nf_units: usize, source: usize, dest: usize) -> Vec<VecDeque<char>> {
    for _tmp in 0..nf_units {
        let item = stacks[source - 1].pop_back().unwrap();
        stacks[dest - 1].push_back(item);
    }
    stacks
}

fn perform_move_9001(mut stacks: Vec<VecDeque<char>>, nf_units: usize, source: usize, dest: usize) -> Vec<VecDeque<char>> {
    let mut multi_crate_holder = VecDeque::new();
    for _tmp in 0..nf_units {
        multi_crate_holder.push_back(stacks[source - 1].pop_back().unwrap());
    }
    for _tmp in 0..nf_units {
        stacks[dest - 1].push_back(multi_crate_holder.pop_back().unwrap());
    }
    stacks
}

fn main() {
    let file_content = File::open("input.txt").expect("Unable to open file");
    let file_content = BufReader::new(file_content);

    let mut line_iter = file_content.lines();

    // Read the first line to determine how many stacks there are
    let mut input_line = line_iter.next().expect("Unable to read line").unwrap();
    let nf_stacks = ( input_line.len() + 1 ) / 4;
    let mut stacks: Vec<VecDeque<char>>= vec![VecDeque::new(); nf_stacks];

    loop {
        // We need to track this to figure out when the stack diagram ends
        let mut nf_crates_in_row = 0;
        for (col, letter) in input_line.chars().enumerate() {
            match letter {
                'A'..='Z' => {
                    nf_crates_in_row += 1;
                    stacks[(col - 1) / 4].push_front(letter);
                },
                _ => {}
            }
        }

        input_line = line_iter.next().unwrap().unwrap();
        if nf_crates_in_row == 0 {
            println!("Reached the end of stack diagram");
            break;
        }
    }
    print_stacks(&stacks);

    let re = Regex::new(r"^move (\d+) from (\d+) to (\d+)$").unwrap();
    loop {
        if let Some(temp) = line_iter.next() {
            input_line = temp.unwrap();
            let cap = re.captures(&input_line).unwrap();
            let nf_units = cap[1].parse::<usize>().unwrap();
            let source = cap[2].parse::<usize>().unwrap();
            let dest = cap[3].parse::<usize>().unwrap();
            stacks = perform_move_9001(stacks, nf_units, source, dest);
            print_stacks(&stacks);
        } else {
            println!("Reached the end of input");
            break;
        }
    }

    print_stacks(&stacks);

    // Print result
    for stack in stacks {
        println!("{}", stack.back().unwrap());
    }
}
