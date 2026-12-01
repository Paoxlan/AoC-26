use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;

fn main() {
    let input = File::open("input.txt")
        .expect("Failed to read input file");
    let buf_reader = BufReader::new(input);
    let lines = buf_reader.lines();

    let mut ids: HashMap<String, u32> = HashMap::new();

    for line in lines {
        let id = line.expect("Failed to read line");

        ids.entry(id)
            .and_modify(|e| *e += 1)
            .or_insert(1);
    }

    let mut sorted_ids: Vec<(String, u32)> = ids.into_iter().collect();
    sorted_ids.sort_unstable_by(|a, b| a.1.cmp(&b.1));

    let mut result: u32 = 0;
    for (id, _) in sorted_ids.into_iter().take(3) {
        let value: u32 = id.parse().unwrap();
        if result == 0 {
            result = value;
        } else {
            result *= value;
        }
    }

    println!("Result: {}", result);
}
