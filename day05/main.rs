use std::collections::HashSet;

const BUTTONS: &str = "[/2] [*8] [3] [oct] [1->9] [4] [bksp] [0->9] [*6]";
//const BUTTONS: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

fn main() {
    let buttons: Vec<Button> = BUTTONS.split(' ').map(Button::from).collect();

    // Get unique results from all cominations of up to 3 buttons
    let mut results: HashSet<String> = HashSet::new();
    for i in 1..=3 {
        for seq in sequences(&buttons, i) {
            results.insert(
                seq.iter()
                    .fold(String::from("0"), |acc, button| button.process(&acc)),
            );
        }
    }

    println!(
        "Part 1: {}",
        results
            .iter()
            .map(|x| x.parse::<i32>().unwrap())
            .sum::<i32>()
    );

    // Try every combination of all buttons and stop at each repeated or too-large number
    let mut results: HashSet<String> = HashSet::new();
    let mut queue = vec![String::from("0")];
    while let Some(num) = queue.pop() {
        for button in &buttons {
            let next_num = button.process(&num);
            if next_num.len() < 5 && results.insert(next_num.clone()) {
                queue.push(next_num);
            }
        }
    }

    println!(
        "Part 2: {}",
        results
            .iter()
            .map(|x| x.parse::<i32>().unwrap())
            .sum::<i32>()
    );
}

/// Get all possible sequences of up to `len` buttons
fn sequences(buttons: &[Button], len: usize) -> Vec<Vec<Button>> {
    if len == 1 {
        return buttons.iter().map(|x| vec![*x]).collect::<Vec<_>>();
    }
    let mut result = Vec::new();
    for i in 0..buttons.len() {
        let button = buttons[i];
        for mut x in sequences(buttons, len - 1) {
            x.push(button);
            result.push(x);
        }
    }
    result
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Display(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

impl Button {
    fn process(&self, value: &str) -> String {
        //println!("{value} {self:?}");
        let num: i32 = value.parse().unwrap();
        match self {
            Button::Display(x) => {
                if value == "0" {
                    x.to_string()
                } else {
                    value.to_string() + &x.to_string()
                }
            }
            Button::Multiply(x) => (num * x).to_string(),
            Button::Divide(x) => (num / x).to_string(),
            Button::Replace(a, b) => value.replace(&a.to_string(), &b.to_string()),
            Button::Octal => format!("{num:o}"),
            Button::Backspace => {
                if value.len() == 1 {
                    String::from("0")
                } else {
                    String::from(&value[0..value.len() - 1])
                }
            }
        }
    }
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        match &value[1..=1] {
            "*" => Button::Multiply(value[2..value.len() - 1].parse().unwrap()),
            "/" => Button::Divide(value[2..value.len() - 1].parse().unwrap()),
            "o" => Button::Octal,
            "b" => Button::Backspace,
            _ => {
                if value.find('-').is_some() {
                    let (from, to) = value[1..value.len() - 1].split_once("->").unwrap();
                    Button::Replace(from.parse().unwrap(), to.parse().unwrap())
                } else {
                    Button::Display(value[1..value.len() - 1].parse().unwrap())
                }
            }
        }
    }
}
