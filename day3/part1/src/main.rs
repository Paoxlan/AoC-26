use std::fs::File;
use std::io::{BufRead, BufReader};

fn is_tree(c: char) -> bool {
    c == '#'
}

fn get_potential_distance(y: &Vec<char>, x: usize) -> Vec<usize> {
    let mut distances: Vec<usize> = Vec::new();
    let char = y[x];
    if !is_tree(char) {
        return distances;
    }

    for other_x in (x + 1)..y.len() {
        let other_char = y[other_x];
        if is_tree(other_char) {
            distances.push(other_x - x);
        }
    }

    distances
}

fn process_spot(map: &Vec<Vec<char>>, y: usize, x: usize) -> usize {
    let mut squares: usize = 0;
    let distances = get_potential_distance(&map[y], x);

    for distance in distances {
        let y_check = y + distance;
        if y_check >= map.len() {
            continue;
        }

        if is_tree(map[y_check][x]) && is_tree(map[y_check][x + distance]) {
            squares += 1;
            continue;
        }
    }

    squares
}

fn main() {
    let input = File::open("input.txt")
        .expect("Failed to read input file");
    let buf_reader = BufReader::new(input);
    let lines = buf_reader.lines();

    let mut map: Vec<Vec<char>> = Vec::new();

    for line in lines {
        let line = line.expect("Failed to read line");

        let mut chars: Vec<char> = Vec::with_capacity(line.len());
        for char in line.chars() {
            chars.push(char);
        }
        map.push(chars);
    }

    let mut squares = 0;
    // let mut distance = 0;
    for y in 0..map.len() {
        for x in 0..map[y].len() {
            // println!("{}", map.)
            println!("{x}, {y}");
            squares += process_spot(&map, y, x);
        }
    }

    println!("Total squares: {squares}");
}