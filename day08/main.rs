fn main() {
    //const SEED: &str = "vnjqwtdb";
    //const PW_START: usize = 1683;
    //const PW_LENGTH: usize = 16;
    const SEED: &str = "abcde";
    const PW_START: usize = 60;
    const PW_LENGTH: usize = 8;
    const PT2_PW_START: usize = PW_START + 100000000000000;

    println!(
        "Part 1: {}",
        &generate_string(SEED, PW_START + PW_LENGTH)[PW_START - 1..PW_START - 1 + PW_LENGTH] //&string[PW_START - 1..PW_START - 1 + PW_LENGTH]
    );
    println!("Part 2: {}", get_password(SEED, PT2_PW_START, PW_LENGTH));
}

fn get_password(seed: &str, start: usize, pw_length: usize) -> String {
    let mut full_len = seed.len();
    let mut i = 1;
    loop {
        if full_len >= start + pw_length {
            break;
        }
        full_len += i;
        i += 1;
    }

    assert!(pw_length < i);

    //println!("i: {i},  len: {full_len}, start: {start}");

    let length_from_end_to_start = full_len - start;
    let mut haystack = generate_string(seed, i + length_from_end_to_start);
    let length_from_end_to_pw = full_len - start + pw_length;
    let pw_start = i + length_from_end_to_pw - 1;
    haystack[pw_start..pw_start + pw_length]
        .chars()
        .rev()
        .collect()

    /*
    let st = generate_string(seed, i + pw_length);
    println!("st.len = {}", st.len());

    //String::from(&st[60..60 + pw_length])
    String::new()
        */
}

fn generate_string(seed: &str, min_length: usize) -> String {
    //println!("generate_string: {seed}, {min_length}");
    let mut result = String::from(seed);
    let mut i = 0;
    while result.len() < min_length {
        let sub: String = result[i..i + i + 1].chars().rev().collect();
        result.push_str(&sub);
        i += 1;
    }
    result
}

/*
fn generate_string3(seed: &str, start: usize, length: usize) -> String {
    let mut result = String::from(seed);
    let mut i = 0;
    while result.len() < start + length {
        let sub: String = result[i..i + i + 1].chars().rev().collect();
        result.push_str(&sub);
        i += 1;

        let rev = result.chars();
        let rev: String = rev.rev().collect();
        println!("{rev}");
        if i > 13 {
            break;
        }
    }

    result
}
*/
