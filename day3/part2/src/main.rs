use std::fs::File;
use std::io::{BufRead, BufReader};

fn is_tree(c: char) -> bool {
    c == '#'
}

fn get_potential_distance(map: &Vec<Vec<char>>, y: usize, x: usize) -> Vec<(usize, usize)> {
    let mut distances: Vec<(usize, usize)> = Vec::new();
    if !is_tree(map[y][x]) {
        return distances;
    }

    for other_y in y..map.len() {
        for other_x in (x + 1)..map[other_y].len() {
            if is_tree(map[other_y][other_x]) {
                let dx = other_x - x;
                let dy = other_y - y;
                distances.push((dx, dy));
            }
        }
    }

    distances
}

fn process_spot(map: &Vec<Vec<char>>, y: usize, x: usize) -> usize {
    let mut squares: usize = 0;

    for (dx, dy) in get_potential_distance(&map, y, x) {
        if x < dy {
            continue;
        }

        let c3_x = x - dy;
        let c3_y = y + dx;

        let c4_x = x + dx - dy;
        let c4_y = y + dy + dx;

        let has_c3 = map
            .get(c3_y)
            .and_then(|row| row.get(c3_x))
            .is_some_and(|&char| is_tree(char));

        let has_c4 = map
            .get(c4_y)
            .and_then(|row| row.get(c4_x))
            .is_some_and(|&char| is_tree(char));

        if has_c3 && has_c4 {
            squares += 1;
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

        let chars: Vec<char> = line.chars().collect();
        map.push(chars);
    }

    let mut squares = 0;
    for y in 0..map.len() {
        for x in 0..map[y].len() {
            squares += process_spot(&map, y, x);
        }
    }

    println!("Total squares: {squares}");
}