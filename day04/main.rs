fn main() {
    let input = include_str!("input.txt");

    let part1 = get_instruction_len(input);
    println!("Part 1: {part1}");

    let mut no_newlines = String::new();
    for line in input.lines() {
        no_newlines.push_str(line);
    }
    let part2 = get_instruction_len(&no_newlines);
    println!("Part 2: {part2}");
}

fn get_instruction_len(input: &str) -> usize {
    input
        .lines()
        .map(String::from)
        .map(|x| {
            'outer: for i in 0..x.len() {
                // Get progressively larger instruction sets from beginning of barcode
                let size = i + 1;
                let mut instr = String::from(&x[0..size]);

                // Break the barcode into chunks to test instructions against
                for part in 1..(x.len() / size) + 1 {
                    let idx = part * size;
                    // Instructions might go past end of barcode and are cut off
                    if idx == x.len() {
                        break;
                    }
                    // Final chunk might be smaller than `size`
                    let chunk = if idx + size > x.len() {
                        &x[idx..]
                    } else {
                        &x[idx..idx + size]
                    };

                    for (j, c) in chunk.chars().enumerate() {
                        if c == '?' {
                            continue;
                        }
                        if &instr[j..j + 1] == "?" {
                            // Instruction wildcards are set to the first match
                            instr.replace_range(j..j + 1, &String::from(c));
                            continue;
                        }
                        if instr[j..j + 1] != String::from(c) {
                            continue 'outer;
                        }
                    }
                }
                return size;
            }
            x.len()
        })
        .sum()
}
