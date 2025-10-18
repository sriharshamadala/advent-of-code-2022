use std::fs::File;
use std::io::prelude::*;
use std::collections::{VecDeque, HashSet};

fn is_marker(mut data: VecDeque<char>, marker_len: i32) -> bool {
    let mut data_set = HashSet::new();
    for _temp in 0..marker_len {
        let curr_char = data.pop_front().unwrap();
        if data_set.contains(&curr_char) {
            return false;
        } else {
            data_set.insert(curr_char);
        }
    }
    return true;
}

fn main() {
    let mut file_content = File::open("input.txt").expect("Unable to open file");
    let mut datastream = String::new();
    file_content.read_to_string(&mut datastream);

    let mut marker = VecDeque::new();
    let marker_len = 14;
    let mut iter = datastream.chars();
    let mut result = 0;

    // For now not handling edge cases
    for _temp in 0..marker_len {
        marker.push_back(iter.next().unwrap());
    }
    result = marker_len;

    loop {
        if is_marker(marker.clone(), marker_len) {
            break;
        }

        if let Some(curr_char) = iter.next() {
            marker.push_back(curr_char);
            marker.pop_front();
            result += 1;
        } else {
            break;
        }
    }

    println!("Result = {}", result);
}
