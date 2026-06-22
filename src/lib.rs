pub mod lexer;
pub mod syntax_analyzer;

pub mod evaluator {
    use std::collections::HashMap;

    use crate::lexer::Tokens;
    use crate::syntax_analyzer::TokStream;

    pub fn evaluate_expression(
        input: String,
        environment: &mut HashMap<String, i32>,
    ) -> Result<i32, String> {
        let tokens = Tokens::get_tokens(input.clone());
        let result = TokStream::from_tokens(tokens)?
                        .disambiguate_minus().shunting_yard()?
                        .build_syntax_tree()?
                        .evaluate(environment)?;
        Ok(result)
    }
}
