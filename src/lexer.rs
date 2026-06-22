#[derive(Debug, Clone, Eq, PartialEq, Copy)]
pub enum Tokens{
    Add,
    Sub,
    Mul,
    UnaryMinus,
    Div,
    Exp,
    Equals,
    Num(char),
    Ident(char),
    LeftParen,
    RightParen,
    WhiteSpace,
    Newline,
    Invalid
}
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ExprTokens{
    Op(Tokens),
    Num(i32),
    Ident(String),
    LeftParen,
    RightParen,
    Invalid
}
impl Tokens{
    pub fn get_tokens(input : String) -> Vec<Tokens>{
        let mut tokens = Vec::new();
        for ch in input.chars(){
            match ch {
                '0'..='9' => tokens.push(Self::Num(ch)),
                ' ' => tokens.push(Self::WhiteSpace),
                '\n' => tokens.push(Self::Newline),
                'a'..='z' | 'A'..='Z' => tokens.push(Self::Ident(ch)),
                '+' => tokens.push(Self::Add),
                '-' => tokens.push(Self::Sub),
                '*' => tokens.push(Self::Mul),
                '/' => tokens.push(Self::Div),
                '^' => tokens.push(Self::Exp),
                '=' => tokens.push(Self::Equals),
                '(' => tokens.push(Self::LeftParen),
                ')' => tokens.push(Self::RightParen),
                _ => tokens.push(Self::Invalid)
            }
        }
        //
        return tokens;
    }
    pub fn create_expression_tokens(input: Vec<Tokens>) -> Result<Vec<ExprTokens>, &'static str>{
        let mut expr_tokens = Vec::new();
        let mut current_ident = String::new();
        let mut current_num = String::new();
        for token in input{
            if !matches!(token, Tokens::Ident(_)) && !current_ident.is_empty() {
                expr_tokens.push(ExprTokens::Ident(current_ident.clone()));
                current_ident.clear();
            }
            if !matches!(token, Tokens::Num(_)) && !current_num.is_empty() {
                let num :i32 = current_num.trim().parse().unwrap();
                expr_tokens.push(ExprTokens::Num(num));
                current_num.clear();
            }
            match token{
                Tokens::Invalid => return Err("Invalid token"),
                Tokens::Add => expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Sub => expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Div => expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Equals=>expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Mul => expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Exp => expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Ident(c) => current_ident.push(c),
                Tokens::Num(c) => current_num.push(c),
                Tokens::LeftParen => expr_tokens.push(ExprTokens::LeftParen),
                Tokens::RightParen => expr_tokens.push(ExprTokens::RightParen),
                _ => (),
            }
        }
        if !current_ident.is_empty() {
            expr_tokens.push(ExprTokens::Ident(current_ident));
        }
        if !current_num.is_empty(){
            let num :i32 = current_num.trim().parse().unwrap();
            expr_tokens.push(ExprTokens::Num(num));
        }
        Ok(expr_tokens)
    }
}
#[cfg(test)]
mod tests{
    use crate::syntax_analyzer::TokStream;

use super::*;
    #[test]
    fn calculation_expression_tokens() {
        let expr = String::from("1 + 1 / 2");
        let expected_out = vec![Tokens::Num('1'),Tokens::WhiteSpace,Tokens::Add,Tokens::WhiteSpace,Tokens::Num('1'),Tokens::WhiteSpace,Tokens::Div,Tokens::WhiteSpace,Tokens::Num('2')];
        assert_eq!(Tokens::get_tokens(expr),expected_out);
    }
    #[test]
    fn assign_expression_tokens() {
        let expr = String::from("a=5");
        let expected_out = vec![Tokens::Ident('a'),Tokens::Equals,Tokens::Num('5')];
        assert_eq!(Tokens::get_tokens(expr),expected_out);
    }
    #[test]
    fn calculation_expression_to_exprtokens(){
        let expr = Tokens::get_tokens(String::from("11+36"));
        let expected_out = vec![ExprTokens::Num(11),ExprTokens::Op(Tokens::Add),ExprTokens::Num(36)];
        let expr = TokStream::from_tokens(expr).unwrap();
        assert_eq!(expr,TokStream::new(expected_out));
    }
     #[test]
    fn assign_expression_to_exprtokens(){
        let expr = Tokens::get_tokens(String::from("age     = 36"));
        let expected_out = vec![ExprTokens::Ident(String::from("age")),ExprTokens::Op(Tokens::Equals),ExprTokens::Num(36)];
        let expr =TokStream::from_tokens(expr).unwrap();
        assert_eq!(expr,TokStream::new(expected_out));
    }
    
}