use std::fs::read_to_string;

const UNDETERMINED: u8 = b'?';

fn get_required_instructions(barcode: &String) -> usize {
    'chunk: for instructions in 1..barcode.len() {
        let mut pattern: Vec<u8> = Vec::with_capacity(instructions);
        pattern.resize(instructions, UNDETERMINED);

        for chunk in barcode.as_bytes().chunks(instructions) {
            for (i, c) in chunk.iter().enumerate() {
                if pattern[i] == UNDETERMINED {
                    pattern[i] = *c;
                } else if *c != UNDETERMINED && pattern[i] != *c {
                    continue 'chunk;
                }
            }
        }

        return instructions;
    }

    barcode.len()
}

fn main() {
    let input = read_to_string("input.txt")
        .expect("Failed to read input file")
        .replace('\n', "");

    println!("Required instructions: {}", get_required_instructions(&input));
}
