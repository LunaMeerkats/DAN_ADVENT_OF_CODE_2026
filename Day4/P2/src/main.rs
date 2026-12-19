use std::fs;
fn min_instructions(barcode: &str) -> usize {
	let bytes = barcode.as_bytes();
	for period in 1..=bytes.len() {
		let mut slots = vec![b'?'; period];
		let mut valid = true;
		for (i, &color) in bytes.iter().enumerate() {
			if color == b'?' {
				continue;
			}
			let slot = &mut slots[i % period];
			if *slot != b'?' && *slot != color {
				valid = false;
				break;
			}
			*slot = color;
		}
		if valid {
			return period;
		}
	}
	0
}
fn main() {
	let input = fs::read_to_string("input").expect("failed to read input");
	let total = min_instructions(&input.lines().collect::<String>());
	println!("{total}");
}

#[cfg(test)]
mod tests {
	use super::min_instructions;
	#[test]
	fn examples() {
		let examples = [
			"rgbrgbrgbr",
			"?rv",
			"o??v???y",
			"??bg?v??",
			"??b?????",
			"???",
		];
		assert_eq!(
			examples.iter().map(|s| min_instructions(s)).sum::<usize>(),
			16
		);
	}
}

#[test]
fn part_two_example() {
	assert_eq!(
		min_instructions("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
		16
	);
}
