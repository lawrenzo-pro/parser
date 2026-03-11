pub mod lexer;
pub mod syntax_analyzer;

pub mod evaluator{
    use std::collections::HashMap;

    use crate::lexer::Tokens;
    use crate::syntax_analyzer::{build_syntax_tree,shunting_yard,disambiguate_minus,evaluate};

    pub fn evaluate_expression(input :String, environment: &mut HashMap<String,i32>) -> Result<i32, String>{
        let tokens = Tokens::get_tokens(input.clone());
        let exprtoks = Tokens::create_expression_tokens(tokens)?;
        let exprtoks = disambiguate_minus(exprtoks);
        let exprtoks = shunting_yard(exprtoks)?;
        let expression = build_syntax_tree(exprtoks)?;
        let result = evaluate(&expression,  environment)?;
        Ok(result)
    }
}