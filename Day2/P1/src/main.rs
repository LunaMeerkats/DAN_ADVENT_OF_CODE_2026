use std::fs;

fn main() {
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
            
            if character == text_character {
                if character == 'v' {
                    character_iter = character_iter_start.clone();
                }
                break;
            }

            if character == 'v' {
                character_iter = character_iter_start.clone();
            }

        }
    }
    println!("{}", distance)
}
