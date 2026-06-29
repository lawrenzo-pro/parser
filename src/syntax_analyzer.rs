use std::collections::HashMap;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokStream {
    tokens: Vec<ExprTokens>,
}
use crate::lexer::{ExprTokens, Tokens};
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Expression {
    Number(i128),
    Identifier(String),
    UnaryOperation {
        operator: Tokens,
        operand: Box<Expression>,
    },
    BinaryOperation {
        left: Box<Expression>,
        operator: Tokens,
        right: Box<Expression>,
    },
    Assignment {
        ident: String,
        value: Box<Expression>,
    },
}
fn precedence(token: &Tokens) -> i32 {
    match token {
        Tokens::Add | Tokens::Sub => 2,
        Tokens::Mul | Tokens::Div => 3,
        Tokens::Exp => 5,
        Tokens::Fact => 6,
        Tokens::Equals => 1,
        Tokens::UnaryMinus => 4,
        _ => 0,
    }
}
fn left_associative(op: &Tokens) -> bool {
    match op {
        Tokens::Exp | Tokens::Fact | Tokens::Equals | Tokens::UnaryMinus => false,
        _ => true,
    }
}
fn fact(n: i128) -> Result<i128, String> {
    if n < 0 {
        return Err("Factorial is not defined for negative numbers".to_string());
    }
    let mut result: i128 = 1;
    for i in 1..=n {
        result = result
            .checked_mul(i)
            .ok_or_else(|| "Factorial resulted in overflow".to_string())?;
    }
    Ok(result)
}
impl TokStream {
    #[cfg(test)]
    pub fn new(input: Vec<ExprTokens>) -> Self {
        Self { tokens: input }
    }
    pub fn from_tokens(input: Vec<Tokens>) -> Result<TokStream, &'static str> {
        let mut expr_tokens = Vec::new();
        let mut current_ident = String::new();
        let mut current_num = String::new();
        for token in input {
            if !matches!(token, Tokens::Ident(_)) && !current_ident.is_empty() {
                expr_tokens.push(ExprTokens::Ident(current_ident.clone()));
                current_ident.clear();
            }
            if !matches!(token, Tokens::Num(_)) && !current_num.is_empty() {
                let num: i128 = current_num.trim().parse().unwrap();
                expr_tokens.push(ExprTokens::Num(num));
                current_num.clear();
            }
            match token {
                Tokens::Invalid => return Err("Invalid token"),
                Tokens::Add => expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Sub => expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Div => expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Equals => expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Mul => expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Exp => expr_tokens.push(ExprTokens::Op(token)),
                Tokens::Fact => expr_tokens.push(ExprTokens::Op(token)),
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
        if !current_num.is_empty() {
            let num: i128 = current_num.trim().parse().unwrap();
            expr_tokens.push(ExprTokens::Num(num));
        }
        Ok(TokStream {
            tokens: expr_tokens,
        })
    }
    pub fn disambiguate_minus(&self) -> Self {
        let mut result = Vec::new();
        let mut expect_operand = true;
        for token in self.tokens.clone() {
            match token {
                ExprTokens::Op(Tokens::Sub) if expect_operand => {
                    result.push(ExprTokens::Op(Tokens::UnaryMinus));
                }
                ExprTokens::Op(_) | ExprTokens::LeftParen => {
                    result.push(token);
                    expect_operand = true;
                }
                ExprTokens::Num(_) | ExprTokens::Ident(_) | ExprTokens::RightParen => {
                    result.push(token);
                    expect_operand = false;
                }
                _ => result.push(token),
            }
        }
        return TokStream { tokens: result };
    }
    pub fn shunting_yard(&self) -> Result<Self, &'static str> {
        let mut output = Vec::new();
        let mut operator_stack: Vec<ExprTokens> = Vec::new();
        for token in self.tokens.clone() {
            match token {
                ExprTokens::Num(_) | ExprTokens::Ident(_) => output.push(token),
                ExprTokens::LeftParen => operator_stack.push(token),
                ExprTokens::RightParen => {
                    let mut found_paren = false;
                    while let Some(top) = operator_stack.last() {
                        if let ExprTokens::LeftParen = top {
                            found_paren = true;
                            break;
                        }
                        output.push(operator_stack.pop().unwrap());
                    }
                    if found_paren {
                        operator_stack.pop();
                    } else {
                        return Err("Right parenthesis without left parenthesis");
                    }
                }
                ExprTokens::Op(ref op1) => {
                    while let Some(top) = operator_stack.last() {
                        if let ExprTokens::Op(op2) = top {
                            let prec1 = precedence(op1);
                            let prec2 = precedence(op2);
                            let is_left = left_associative(op1);
                            if (is_left && prec1 <= prec2) || (!is_left && prec1 < prec2) {
                                output.push(operator_stack.pop().unwrap());
                                continue;
                            }
                        }
                        break;
                    }
                    operator_stack.push(token);
                }
                ExprTokens::Invalid => return Err("Encountered an invalid token"),
            }
        }
        while let Some(top) = operator_stack.pop() {
            if let ExprTokens::LeftParen = top {
                return Err("Missing right parenthesis");
            }
            output.push(top)
        }
        Ok(TokStream { tokens: output })
    }
    pub fn build_syntax_tree(&self) -> Result<Expression, &'static str> {
        let mut stack: Vec<Expression> = Vec::new();
        for token in self.tokens.clone() {
            match token {
                ExprTokens::Num(n) => stack.push(Expression::Number(n)),
                ExprTokens::Ident(name) => stack.push(Expression::Identifier(name)),
                ExprTokens::Op(Tokens::UnaryMinus) => {
                    let operand = stack.pop().ok_or("Invalid operand")?;
                    stack.push(Expression::UnaryOperation {
                        operator: Tokens::UnaryMinus,
                        operand: Box::new(operand),
                    })
                }
                ExprTokens::Op(Tokens::Fact) => {
                    let operand = stack
                        .pop()
                        .ok_or("Missing operand for factorial")?;
                    stack.push(Expression::UnaryOperation {
                        operator: Tokens::Fact,
                        operand: Box::new(operand),
                    });
                }
                ExprTokens::Op(op) => {
                    let right = stack
                        .pop()
                        .ok_or("Invalid expression: missing right operand")?;
                    let left = stack
                        .pop()
                        .ok_or("Invalid expression: missing left operand")?;
                    match op {
                        Tokens::Equals => {
                            if let Expression::Identifier(ident_name) = left {
                                stack.push(Expression::Assignment {
                                    ident: ident_name,
                                    value: Box::new(right),
                                });
                            } else {
                                return Err("Left side must be an identifier");
                            }
                        }
                        _ => stack.push(Expression::BinaryOperation {
                            left: Box::new(left),
                            operator: op,
                            right: Box::new(right),
                        }),
                    }
                }
                ExprTokens::LeftParen | ExprTokens::RightParen => {
                    return Err("Unexpected parenthesis found in postfix expression");
                }
                ExprTokens::Invalid => return Err("Invalid token!"),
            }
        }

        if stack.len() == 1 {
            Ok(stack.pop().unwrap())
        } else {
            Err("Invalid expression:operands without operator")
        }
    }
}
impl Expression {
    pub fn evaluate(&self, env: &mut HashMap<String, i128>) -> Result<i128, String> {
        match self {
            Expression::Number(num) => Ok(*num),
            Expression::Identifier(name) => env
                .get(name)
                .copied()
                .ok_or_else(|| format!("variable {name} is undefined!")),
            Expression::Assignment { ident, value } => {
                let eval_result = value.evaluate(env)?;
                env.insert(ident.clone(), eval_result);
                Ok(eval_result)
            }
            Expression::UnaryOperation { operator, operand } => {
                let val :i128 = operand.evaluate(env)?;
                match operator {
                    Tokens::UnaryMinus => val.checked_neg().ok_or_else(|| "Negation resulted in overflow".to_string()),
                    Tokens::Fact => fact(val),
                    _ => Err("Invalid unary operation".to_string()),
                }
            }
            Expression::BinaryOperation {
                left,
                operator,
                right,
            } => {
                let left_val = left.evaluate(env)?;
                let right_val = right.evaluate(env)?;
                match operator {
                    Tokens::Add => left_val
                        .checked_add(right_val)
                        .ok_or_else(|| "Addition resulted in overflow".to_string()),
                    Tokens::Sub => left_val
                        .checked_sub(right_val)
                        .ok_or_else(|| "Subtraction resulted in underflow".to_string()),
                    Tokens::Div => {
                        if right_val == 0 {
                            return Err("Division by zero is not allowed".to_string());
                        } else {
                            Ok(left_val / right_val)
                        }
                    }
                    Tokens::Mul => left_val
                        .checked_mul(right_val)
                        .ok_or_else(|| "Multiplication resulted in overflow".to_string()),
                    Tokens::Exp => {
                        if right_val < 0 {
                            Err("Negative exponents not supported for integers".to_string())
                        } else {
                            left_val
                                .checked_pow(right_val as u32)
                                .ok_or_else(|| "Exponentiation resulted in overflow".to_string())
                        }
                    }
                    _ => Err("Invalid mathematical operator".to_string()),
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::{lexer::ExprTokens, syntax_analyzer::TokStream, *};
    #[test]
    fn shunting_yard_expr_test() {
        let expr = TokStream::from_tokens(lexer::Tokens::get_tokens("1 + 12".to_string())).unwrap();
        let expected = vec![
            ExprTokens::Num(1),
            ExprTokens::Num(12),
            ExprTokens::Op(lexer::Tokens::Add),
        ];
        let tok_expected = TokStream::new(expected);
        let after_shunt = expr.shunting_yard().unwrap();
        assert_eq!(after_shunt, tok_expected);
    }
    #[test]
    fn shunting_yard_assign_test() {
        let expr =
            TokStream::from_tokens(lexer::Tokens::get_tokens("age = 1 + 12".to_string())).unwrap();
        let expected = vec![
            ExprTokens::Ident("age".to_string()),
            ExprTokens::Num(1),
            ExprTokens::Num(12),
            ExprTokens::Op(lexer::Tokens::Add),
            ExprTokens::Op(lexer::Tokens::Equals),
        ];
        let expected = TokStream::new(expected);
        let after_shunt = expr.shunting_yard().unwrap();
        assert_eq!(after_shunt, expected);
    }
    #[test]
    fn eval_expression() {
        let tokens = lexer::Tokens::get_tokens("1 + 22/2 * 2".to_string());
        let expr = TokStream::from_tokens(tokens)
            .unwrap()
            .disambiguate_minus()
            .shunting_yard()
            .unwrap()
            .build_syntax_tree()
            .unwrap();
        let mut environment: HashMap<String, i128> = HashMap::new();
        let result = expr.evaluate(&mut environment).unwrap();
        assert_eq!(result, 23);
    }
    #[test]
    fn eval_assignment() {
        let tokens = lexer::Tokens::get_tokens("age = 1 + 22/2 * 2".to_string());
        let exp = TokStream::from_tokens(tokens)
            .unwrap()
            .disambiguate_minus()
            .shunting_yard()
            .unwrap()
            .build_syntax_tree()
            .unwrap();
        let mut environment: HashMap<String, i128> = HashMap::new();
        let _ = exp.evaluate(&mut environment).unwrap();
        let tokens = lexer::Tokens::get_tokens("age".to_string());
        let result = TokStream::from_tokens(tokens)
            .unwrap()
            .disambiguate_minus()
            .shunting_yard()
            .unwrap()
            .build_syntax_tree()
            .unwrap()
            .evaluate(&mut environment)
            .unwrap();
        assert_eq!(result, 23);
    }
}
