use std::collections::HashSet;
use std::fs::read_to_string;

const MAX_DEPTH: u8 = 3;

#[derive(Debug)]
enum Button {
    Append(char), // [A]
    Multiply(u32), // [*A]
    Divide(u32), // [/A]
    Replace(char, char), // [A->B]
    Octal, // [oct]
    Backspace, // [bksp]
}

fn to_button(str: &str) -> Button {
    let mut chars = str.chars();

    match str {
        "[oct]" => Button::Octal,
        "[bksp]" => Button::Backspace,
        _ if str.contains('*') => {
            let char = chars.nth(2)
                .expect("Failed to read char");

            let digit = char.to_digit(10)
                .expect("char is not a digit");

            Button::Multiply(digit)
        }
        _ if str.contains('/') => {
            let char = chars.nth(2)
                .expect("Failed to read char");

            let digit = char.to_digit(10)
                .expect("char is not a digit");

            Button::Divide(digit)
        },
        _ if str.contains("->") => Button::Replace(
            chars.nth(1).unwrap(),
            chars.nth(2).unwrap(),
        ),
        _ => Button::Append(chars.nth(1).unwrap()),
    }
}

fn press_button(button: &Button, str: &mut String, pressed: &mut String) {
    match button {
        Button::Append(char) => {
            str.push(*char);
            pressed.push_str(format!(" [{char}]").as_str());
        },
        Button::Multiply(a) => {
            if let Ok(val) = str.parse::<u32>() {
                *str = (val * *a).to_string();
                pressed.push_str(format!(" [*{a}]").as_str());
            }
        },
        Button::Divide(a) => {
            if let Ok(val) = str.parse::<u32>() {
                *str = (val / *a).to_string();
                pressed.push_str(format!(" [/{a}]").as_str());
            }
        },
        Button::Replace(a, b) => {
            *str = str.replace(*a, format!("{}", *b).as_str());
            pressed.push_str(format!(" [{a}->{b}]").as_str());
        },
        Button::Octal => {
            if let Ok(val) = str.parse::<u32>() {
                *str = format!("{:o}", val);
                pressed.push_str(" [oct]");
            }
        },
        Button::Backspace => {
            if str.len() > 1 {
                str.remove(str.len() - 1);
            } else {
                *str = String::from("0");
            }

            pressed.push_str(" [bksp]");
        }
    };
}

fn solve(
    depth: u8,
    buttons: &[Button],
    current: &mut String,
    current_pressed: &mut String,
    results: &mut HashSet<u32>,
) -> u32 {
    let mut sum = 0;
    if depth > 0 {
        if let Ok(val) = current.parse::<u32>() {
            if results.insert(val) {
                sum += val;
                println!("{current}: {current_pressed}");
            }
        }
    }

    if depth == MAX_DEPTH {
        return sum;
    }

    for button in buttons {
        let mut next = current.clone();
        let mut next_pressed = current_pressed.clone();

        press_button(button, &mut next, &mut next_pressed);
        sum += solve(depth + 1, buttons, &mut next, &mut next_pressed, results);
    }

    sum
}

fn main() {
    let input = read_to_string("input.txt")
        .expect("Failed to read input file");

    let buttons: Vec<_> = input.split_whitespace()
        .into_iter()
        .map(to_button)
        .collect();

    let mut results: HashSet<u32> = HashSet::new();
    let mut sum: u32 = 0;

    sum += solve(
        0,
        &buttons,
        &mut String::from("0"),
        &mut String::new(),
        &mut results,
    );

    for button in buttons.iter().clone() {
        if let Button::Append(char) = button {
            sum += solve(
                1,
                &buttons,
                &mut String::from(*char),
                &mut format!("[{char}]"),
                &mut results,
            );
        }
    }

    println!("Sum of all button combinations: {sum}");
}
