use std::{
    collections::HashMap, io::{self, Write}, process,
};

fn main() {
    let mut environment: HashMap<String, i128> = HashMap::new();
    loop {
        let mut buff = String::new();
        print!(">> ");
        io::stdout().flush().unwrap();
        match io::stdin().read_line(&mut buff){
            Ok(0) => {println!("Reached EOF");
            break;
        },
            Ok(_) => {
                let buff: String = buff.trim().to_owned();
                if buff == "exit" {
                    process::exit(0);
                }
                let result = parser::evaluator::evaluate_expression(buff, &mut environment);
                match result {
                    Ok(value) => println!("{value}"),
                    Err(e) => println!("Error: {e}"),
                };
            },
            Err(e) => {
                println!("Error reading input: {e}");
                process::exit(1);
            }
        }
        
    }
}
