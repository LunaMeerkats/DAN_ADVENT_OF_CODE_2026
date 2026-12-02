use std::fs;
use std::collections::HashMap;

fn main() {
    let the_numbers_of_doom : String = fs::read_to_string("input").expect("Failed to read input file");
    let list_of_doom : Vec<&str> = the_numbers_of_doom.lines().collect();

    let mut top_three_doomers : HashMap<i32, i32> = HashMap::new();

    for line in list_of_doom {
        let number : i32 = line.parse().expect("Failed to parse number");
        *top_three_doomers.entry(number).or_insert(0) += 1;
    }

    let mut top_three_doomers_vec : Vec<(&i32, &i32)> = top_three_doomers.iter().collect();
    top_three_doomers_vec.sort_by(|a, b| b.1.cmp(a.1));
    
    let mut product : i32 = 1;
    for i in top_three_doomers_vec.len()-3..top_three_doomers_vec.len() {
        product *= *top_three_doomers_vec[i].0;
    }
    println!("Product of top three doomers: {}", product);

}
