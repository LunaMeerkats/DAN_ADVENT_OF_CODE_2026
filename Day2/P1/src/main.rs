use std::fs;

fn main() {
    let text: String = fs::read_to_string("input").expect("Can't read file!");
    println!("{}", middle_loop(text));
}

fn middle_loop(text: String) -> i32 {
    let mut wheel = "roygbv".chars().cycle();
    wheel.next(); // Start on red, so the first step reaches orange.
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

fn old_code() {
    let characters = String::from("roygbv");
    let character_iter_start = characters.chars();

    let text: String = fs::read_to_string("input").expect("Can't read file!");
    let mut text_iter = text.chars();

    let mut distance: i32 = 0;
    let mut character_iter = character_iter_start.clone();
    character_iter.next();

    while let Some(text_character) = text_iter.next() {
        while let Some(character) = character_iter.next() {
            distance += 1;

            if character == 'v' {
                character_iter = character_iter_start.clone();
            }

            if character == text_character {
                break;
            }
        }
    }
    println!("{}", distance)
}
