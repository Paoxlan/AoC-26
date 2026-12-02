use std::collections::{HashMap, HashSet};

const MAX_STEPS: i32 = 6;

fn get_steps(current_step: i32, next_step: i32) -> i32 {
    let mut steps = MAX_STEPS;
    if current_step != next_step {
        if next_step < current_step {
            steps = next_step - current_step + MAX_STEPS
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

    // let mut chars = input.chars();

    let mut rearranged_waypoints: HashSet<char> = HashSet::new();
    let mut rearranged: Vec<char> = Vec::with_capacity(input.len());

    for n in 0..waypoints.len() {
        let c = if n == 0 {
            'r'
        } else {
            let mut c = 'r';
            let mut step = -1;
            for (waypoint, waypoint_step) in &waypoints {
                if rearranged_waypoints.contains(&waypoint) {
                    continue;
                }

                if step < *waypoint_step {
                    c = *waypoint;
                    step = *waypoint_step;
                }
            }

            c
        };

        for char in input.chars() {
            println!("{char} {c}");
            if char == c {
                rearranged.push(c);
            }
        }

        rearranged_waypoints.insert(c);
    }

    for char in rearranged {
        match waypoints.get(&char) {
            Some(next_step) => {
                let steps = get_steps(current_step, *next_step);
                total_steps += steps;
                current_step = *next_step;
            },
            None => {}
        }
    }

    // println!("\n");
    println!("Total steps: {total_steps}");
}
