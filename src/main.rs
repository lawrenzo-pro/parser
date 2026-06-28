use std::{
    collections::HashMap,
    io::{self, Write},
    process,
};

fn main() {
    let mut environment: HashMap<String, i32> = HashMap::new();
    loop {
        let mut buff = String::new();
        print!(">> ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut buff).unwrap();
        let buff: String = buff.trim().to_owned();
        if buff == "exit" {
            process::exit(0);
        }
        let result = parser::evaluator::evaluate_expression(buff, &mut environment);
        match result {
            Ok(value) => println!("{value}"),
            Err(e) => println!("Error: {e}"),
        };
    }
}
