

pub fn polish_calculator(){


    let mut stack = Vec::new();

    
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("Failed to read line");

    for token in input.trim().split_whitespace() {
        match token {
            "+" => {
                let b = stack.pop().expect("Not enough values in the stack");
                let a = stack.pop().expect("Not enough values in the stack");
                stack.push(a + b);
            },
            "-" => {
                let b = stack.pop().expect("Not enough values in the stack");
                let a = stack.pop().expect("Not enough values in the stack");
                stack.push(a - b);
            },
            num_str => {
                let num: f64 = num_str.parse().expect("Invalid number");
                stack.push(num);
            }
        }
    }

    if stack.len() != 1 {
        panic!("The user input has too many values");
    }

    println!("Result: {}", stack.pop().unwrap());
}