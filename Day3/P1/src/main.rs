use std::fs;

fn main() {
	let input = fs::read_to_string("input").expect("Can't read file!");
	let map: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

	let map_size = map.len();
	let tree = b'#';

	let mut squares = 0;

	for size in 1..map_size {
		for row in 0..map_size - size {
			for col in 0..map_size - size {
				if map[row][col] == tree
					&& map[row][col + size] == tree
					&& map[row + size][col] == tree
					&& map[row + size][col + size] == tree
				{
					squares += 1;
				}
			}
		}
	}

	println!("{squares}");
}
