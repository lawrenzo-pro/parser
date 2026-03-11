use std::{
    collections::HashMap, io::{self, Write}, process
};

use parser::lexer::{Tokens};
use parser::syntax_analyzer::{shunting_yard,build_syntax_tree,evaluate};

fn main() {
    let mut environment : HashMap<String,i32> = HashMap::new();
    loop {
        let mut buff = String::new();
        print!(">> ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut buff).unwrap();
        let buff: String = buff.trim().to_owned();
        if buff == "exit" {
            process::exit(0);
        }
        let tokens = Tokens::get_tokens(buff.clone());
        let exprtoks = Tokens::create_expression_tokens(tokens).unwrap();
        let exprtoks = shunting_yard(exprtoks).unwrap();
        let expression = build_syntax_tree(exprtoks).unwrap();
        let result = evaluate(&expression, &mut environment).unwrap();
        println!("{buff} = {result}")
    }
}
