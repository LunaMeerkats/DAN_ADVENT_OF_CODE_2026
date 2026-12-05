use std::collections::HashMap;
use std::fs;

fn main() {
    let text: String = fs::read_to_string("input").expect("Can't read file!");
    println!("{}", calculate_distance(&text));
    let optimized_text = optimize_distance(&text);
    println!("{}", calculate_distance(&optimized_text));
}

fn optimize_distance(text: &str) -> String {
    let reverse_wheel = "rvbgyo".chars();
    let mut character_count = HashMap::new();
    let chars = text.chars();

    for c in chars {
        *character_count.entry(c).or_insert(0) += 1;
    }

    let mut output: String = String::with_capacity(text.len());
    for character in reverse_wheel {
        let amount = character_count.get(&character);

        match amount {
            Some(amount) => {
                let character: &str = &character.to_string();
                output.push_str(&character.repeat(*amount));
            }
            None => {
                eprintln!("No '{}' found.", character);
            }
        }
    }

    output
}

#[expect(unused)]
fn old_optimize_distance(text: String) -> String {
    let reverse_wheel = "rvbgyo".chars();
    let mut character_count = HashMap::new();
    let chars = text.chars();

    for c in chars {
        *character_count.entry(c).or_insert(0) += 1;
    }

    let mut output: String = Default::default();
    for character in reverse_wheel {
        if !text.contains(character) {
            continue;
        };

        let amount = character_count[&character];
        let character: &str = &character.to_string();

        output.push_str(&character.repeat(amount));
    }

    output
}

fn calculate_distance(text: &str) -> i32 {
    let mut wheel = "roygbv".chars().cycle();
    wheel.next();
    let mut distance = 0;

    for target in text.chars() {
        for colour in wheel.by_ref() {
            distance += 1;
            if colour == target {
                break;
            }
        }
    }
    distance
}
