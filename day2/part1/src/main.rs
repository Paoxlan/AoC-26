use std::collections::HashMap;

fn get_steps(current_step: i32, next_step: i32) -> i32 {
    let mut steps = 6;
    if current_step != next_step {
        if next_step < current_step {
            steps = next_step - current_step + 6
        } else {
            steps = (current_step - next_step).abs()
        }
    }

    steps
}

fn main() {
    let waypoints: HashMap<char, i32> = HashMap::from([
        ('r', 1),
        ('o', 2),
        ('y', 3),
        ('g', 4),
        ('b', 5),
        ('v', 6)
    ]);

    let input = std::fs::read_to_string("input.txt")
        .expect("Failed to read file.");

    let mut total_steps = 0;
    let mut current_step = 1;
    for char in input.chars() {
        match waypoints.get(&char) {
            Some(next_step) => {
                let steps = get_steps(current_step, *next_step);
                total_steps += steps;
                current_step = *next_step;
            },
            None => {}
        }
    }

    println!("Total steps: {total_steps}");
}
