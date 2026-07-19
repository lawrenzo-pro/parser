#[derive(Debug, Clone, Eq, PartialEq, Copy)]
pub enum Tokens {
    Add,
    Sub,
    Mul,
    UnaryMinus,
    Div,
    Exp,
    Fact,
    Equals,
    DecimalPoint,
    Num(char),
    Ident(char),
    LeftParen,
    RightParen,
    WhiteSpace,
    Newline,
    Invalid,
}
#[derive(Debug, Clone, PartialEq)]
pub enum ExprTokens {
    Op(Tokens),
    Num(f64),
    Ident(String),
    LeftParen,
    RightParen,
    Invalid,
}
impl Tokens {
    pub fn get_tokens(input: String) -> Vec<Tokens> {
        let mut tokens = Vec::new();
        for ch in input.chars() {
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
                '!' => tokens.push(Self::Fact),
                '=' => tokens.push(Self::Equals),
                '(' => tokens.push(Self::LeftParen),
                ')' => tokens.push(Self::RightParen),
                '.' => tokens.push(Self::DecimalPoint),
                _ => tokens.push(Self::Invalid),
            }
        }
        //
        return tokens;
    }
}
#[cfg(test)]
mod tests {
    use crate::syntax_analyzer::TokStream;

    use super::*;
    #[test]
    fn calculation_expression_tokens() {
        let expr = String::from("1 + 1 / 2");
        let expected_out = vec![
            Tokens::Num('1'),
            Tokens::WhiteSpace,
            Tokens::Add,
            Tokens::WhiteSpace,
            Tokens::Num('1'),
            Tokens::WhiteSpace,
            Tokens::Div,
            Tokens::WhiteSpace,
            Tokens::Num('2'),
        ];
        assert_eq!(Tokens::get_tokens(expr), expected_out);
    }
    #[test]
    fn assign_expression_tokens() {
        let expr = String::from("a=5");
        let expected_out = vec![Tokens::Ident('a'), Tokens::Equals, Tokens::Num('5')];
        assert_eq!(Tokens::get_tokens(expr), expected_out);
    }
    #[test]
    fn calculation_expression_to_exprtokens() {
        let expr = Tokens::get_tokens(String::from("11+36"));
        let expected_out = vec![
            ExprTokens::Num(11.0),
            ExprTokens::Op(Tokens::Add),
            ExprTokens::Num(36.0),
        ];
        let expr = TokStream::from_tokens(expr).unwrap();
        assert_eq!(expr, TokStream::new(expected_out));
    }
    #[test]
    fn assign_expression_to_exprtokens() {
        let expr = Tokens::get_tokens(String::from("age     = 36"));
        let expected_out = vec![
            ExprTokens::Ident(String::from("age")),
            ExprTokens::Op(Tokens::Equals),
            ExprTokens::Num(36.0),
        ];
        let expr = TokStream::from_tokens(expr).unwrap();
        assert_eq!(expr, TokStream::new(expected_out));
    }
}
