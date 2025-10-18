use std::fs::File;
use std::io::{BufRead, BufReader};
use regex::Regex;


fn is_range_fully_contained(range1_start: u32, range1_end: u32, range2_start: u32, range2_end: u32) -> bool {
    if range1_start > range2_start {
        if range2_end >= range1_end {
            return true;
        }
    } else if range1_start == range2_start {
        // There is always overlap
        return true;
    } else {
        if range2_end <= range1_end {
            return true;
        }
    }
    return  false;
}

fn is_range_overlap(range1_start: u32, range1_end: u32, range2_start: u32, range2_end: u32) -> bool {
    !((range2_end < range1_start) || (range2_start > range1_end))
}

fn main() {
    let file_content = File::open("input.txt").expect("Unable to open file");
    let file_content = BufReader::new(file_content);
    let re = Regex::new(r"^(\d+)-(\d+),(\d+)-(\d+)$").unwrap();
    let mut result = 0;

    for line in file_content.lines() {
        let assignment_pair = line.expect("Unable to read line");
        let cap = re.captures(&assignment_pair).unwrap();
        //println!("{} - {}, {} - {}", &cap[1], &cap[2], &cap[3], &cap[4]);
        let range1_start = cap[1].parse::<u32>().unwrap();
        let range1_end = cap[2].parse::<u32>().unwrap();
        let range2_start = cap[3].parse::<u32>().unwrap();
        let range2_end = cap[4].parse::<u32>().unwrap();
        if is_range_overlap(range1_start, range1_end, range2_start, range2_end) {
            result += 1;
        }
    }

    println!("Result = {}", result);
}
