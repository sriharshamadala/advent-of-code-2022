use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashSet;

fn calculate_priority(item: char) -> u32 {
    let ascii = item as u32;
    let priority;
    if (ascii >= 65) && (ascii <= 90) {
        priority = ascii - 64 + 26;
    } else if (ascii >= 97) && (ascii <= 122) {
        priority = ascii - 96;
    } else {
        panic!("Unexpected character in the input")
    }
    //println!("{} - {}", item, priority);
    return priority;
}

fn part1(input: &str) -> u32 {
   let file_content = File::open(input).expect("Unable to open file");
   let file_content = BufReader::new(file_content);
   let mut total_priority = 0;

   for line in file_content.lines() {
        let mut compartment_1_map = HashSet::new();
        let rucksack = line.expect("Unable to read line");
        let mut items = rucksack.chars();
        // Here len return number of bytes, which equals number of chars only for ascii inputs
        // Generic way is to use items.count(), but this consumes items as it has to iterate 
        // till the end to calculate number of characters. We need an items.clone() in that case.
        let nf_items = rucksack.len();

        for _index in 0..nf_items/2 {
            let item = items.next().unwrap();
            compartment_1_map.insert(item);
        }

        for _index in 0..nf_items/2 {
            let item = items.next().unwrap();
            if compartment_1_map.contains(&item) {
                // Found the item that is in both compartments. 
                // Calculate the score and continue to next line
                /* cant do this yet in stable build
                total_priority += match (item as u32) {
                    65..91 => (item as u32) - 64 + 26,    // Uppercase
                    97..123 => (item as u32) - 96,        // Lowercase
                    _ => panic!("Unexpected character in the input")
                };
                */

                //println!("{}", rucksack);
                total_priority += calculate_priority(item);
                break;
            }
        }
   }
   return total_priority;
}

fn part2(input: &str) -> u32 {
   let file_content = File::open(input).expect("Unable to open file");
   let file_content = BufReader::new(file_content);
   let mut total_priority = 0;
   let mut lines = file_content.lines();

   loop {
        let mut elf_1_set = HashSet::new();
        let mut elf_2_set = HashSet::new();
        match lines.next() {
            Some(rucksack) => {
                for item in rucksack.unwrap().chars() {
                    elf_1_set.insert(item);
                }
            },
            None => {
                println!("Unable to read line");
                break;
            }
        }
        // We assume the number of lines is 3n; Hence we can avoid the match for the next two elves
        let rucksack = lines.next().unwrap().unwrap();
        for item in rucksack.chars() {
            // Only store the items that are common to both
            if elf_1_set.contains(&item) {
                elf_2_set.insert(item);
            }
        }

        let rucksack = lines.next().unwrap().unwrap();
        for item in rucksack.chars() {
            // Only store the items that are common to both
            if elf_2_set.contains(&item) {
                total_priority += calculate_priority(item);
                //println!("{} - {}", item, total_priority);
                break;
            }
        }
   }

   return  total_priority;
}

fn main() {
    let total_priority = part2("input.txt");
    println!("Result = {}", total_priority);

}