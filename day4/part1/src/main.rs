use std::fs::File;
use std::io::{BufRead, BufReader};

const UNDETERMINED: u8 = b'?';

fn get_required_instructions(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    'chunk: for instructions in 1..barcode.len() {
        let mut pattern = vec![UNDETERMINED; bytes.len()];

        for chunk in bytes.chunks(instructions) {
            for (i, &c) in chunk.iter().enumerate() {
                if pattern[i] == UNDETERMINED {
                    pattern[i] = c;
                } else if c != UNDETERMINED && pattern[i] != c {
                    continue 'chunk;
                }
            }
        }

        return instructions;
    }

    barcode.len()
}

fn main() {
    let input = File::open("input.txt")
        .expect("Failed to read input file");

    let barcodes: Vec<_> = BufReader::new(input)
        .lines()
        .map_while(Result::ok)
        .collect();

    let mut required_instructions = 0;
    for barcode in barcodes {
        required_instructions += get_required_instructions(&barcode);
    }

    println!("Required instructions: {required_instructions}");
}
