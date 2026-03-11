use std::{collections::HashMap};

use crate::lexer::{ExprTokens, Tokens};
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Expression{
    Number(i32),
    Identifier(String),
    UnaryOperation{
        operator: Tokens,
        operand: Box<Expression>
    },
    BinaryOperation{
        left: Box<Expression>,
        operator: Tokens,
        right: Box<Expression>
    },
    Assignment{
        ident: String,
        value: Box<Expression>
    }
}
pub fn disambiguate_minus(tokens: Vec<ExprTokens>) -> Vec<ExprTokens> {
    let mut result = Vec::new();
    let mut expect_operand = true;
    for token in tokens {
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
    result
}

fn precedence(token: &Tokens) -> i32 {
    match token {
        Tokens::Add | Tokens::Sub => 2,
        Tokens::Mul | Tokens::Div => 3,
        Tokens::Exp => 4,
        Tokens::Equals => 1,
        Tokens::UnaryMinus => 5,
        _ => 0,
    }
}
fn left_associative(op: &Tokens) -> bool {
    match op{
        Tokens::Exp | Tokens::Equals | Tokens::UnaryMinus => false,
        _ => true
    }
}
pub fn shunting_yard(input: Vec<ExprTokens>) -> Result<Vec<ExprTokens>, &'static str> {
    let mut output = Vec::new();
    let mut operator_stack : Vec<ExprTokens> = Vec::new();
    for token in input {
        match token{
            ExprTokens::Num(_) | ExprTokens::Ident(_) => output.push(token),
            ExprTokens::LeftParen => operator_stack.push(token),
            ExprTokens::RightParen => {
                let mut found_paren = false;
                while let Some(top) = operator_stack.last(){
                    if let ExprTokens::LeftParen = top {
                        found_paren = true;
                        break;
                    }
                    output.push(operator_stack.pop().unwrap());
                }
                if found_paren{
                    operator_stack.pop();
                }
                else{
                    return Err("Right parenthesis without left parenthesis")
                }
            }
            ExprTokens::Op(ref op1) => {
                while let Some(top) = operator_stack.last(){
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
            ExprTokens::Invalid => return Err("Encountered an invalid token")
        }
    }
    while let Some(top) = operator_stack.pop(){
        if let ExprTokens::LeftParen = top {
            return Err("Missing right parenthesis");
        }
        output.push(top)
    }
    Ok(output)
}
pub fn build_syntax_tree(input: Vec<ExprTokens>) -> Result<Expression, &'static str>{
    let mut stack: Vec<Expression> = Vec::new();
    for token in input {
        match token {
            ExprTokens::Num(n) => stack.push(Expression::Number(n)),
            ExprTokens::Ident(name) => stack.push(Expression::Identifier(name)),
            ExprTokens::Op(Tokens::UnaryMinus) => {
                let operand = stack.pop().ok_or("Invalid operand")?;
                stack.push(Expression::UnaryOperation { operator: Tokens::UnaryMinus, operand: Box::new(operand) })
            }
            ExprTokens::Op(op) => {
                let right = stack.pop().ok_or("Invalid expression: missing right operand")?;
                let left = stack.pop().ok_or("Invalid expression: missing left operand")?;
                match op {
                    Tokens::Equals => {
                        if let Expression::Identifier(ident_name) = left {
                            stack.push(Expression::Assignment { ident: ident_name, value: Box::new(right) });
                        }else{
                            return Err("Left side must be an identifier")
                        }
                    }
                    _ => {
                        stack.push(Expression::BinaryOperation { left: Box::new(left), operator: op, right: Box::new(right) })
                    }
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
pub fn evaluate(expr: &Expression, env :&mut HashMap<String,i32>) -> Result<i32, String> {
    match expr {
        Expression::Number(num) => Ok(*num),
        Expression::Identifier(name) => {
            env.get(name).copied().ok_or_else(|| format!("variable {name} is undefined!"))
        }
        Expression::Assignment { ident, value } => {
            let eval_result = evaluate(value, env)?;
            env.insert(ident.clone(), eval_result);
            Ok(eval_result)
        }
        Expression::UnaryOperation { operator, operand } => {
            let val = evaluate(operand, env)?;
            match operator {
                Tokens::UnaryMinus => Ok(-val),
                _ => Err("Invalid unary operation".to_string())
            }
        }
        Expression::BinaryOperation { left, operator, right } => {
            let left_val = evaluate(left, env)?;
            let right_val = evaluate(right, env)?;
            match operator {
                Tokens::Add => Ok(left_val+right_val),
                Tokens::Sub => Ok(left_val - right_val),
                Tokens::Div => {
                    if right_val == 0 {
                        return Err("Division by zero is not allowed".to_string())
                    }else{ Ok(left_val/right_val)}
                }
                Tokens::Mul => Ok(left_val * right_val),
                Tokens::Exp => {
                    if right_val < 0 {
                        Err("Negative exponents not supported for integers".to_string())
                    } else {
                        Ok(left_val.pow(right_val as u32))
                    }
                }
                _ => Err("Invalid mathematical operator".to_string()),

            }
        }
    }
}
#[cfg(test)]
mod tests{
    use std::collections::HashMap;

    use crate::{lexer::ExprTokens, syntax_analyzer::{build_syntax_tree, evaluate, shunting_yard}, *};
    #[test]
    fn shunting_yard_expr_test(){
        let expr = lexer::Tokens::create_expression_tokens(lexer::Tokens::get_tokens("1 + 12".to_string())).unwrap();
        let expected = vec![ExprTokens::Num(1),ExprTokens::Num(12),ExprTokens::Op(lexer::Tokens::Add)];
        let after_shunt = shunting_yard(expr).unwrap();
        assert_eq!(after_shunt,expected);
    }
        #[test]
    fn shunting_yard_assign_test(){
        let expr = lexer::Tokens::create_expression_tokens(lexer::Tokens::get_tokens("age = 1 + 12".to_string())).unwrap();
        let expected = vec![ExprTokens::Ident("age".to_string()),ExprTokens::Num(1),ExprTokens::Num(12),ExprTokens::Op(lexer::Tokens::Add),ExprTokens::Op(lexer::Tokens::Equals)];
        let after_shunt = shunting_yard(expr).unwrap();
        assert_eq!(after_shunt,expected);
    }
    #[test]
    fn eval_expression(){
        let tokens = lexer::Tokens::get_tokens("1 + 22/2 * 2".to_string());
        let exprtoks = lexer::Tokens::create_expression_tokens(tokens).unwrap();
        let exprtoks = shunting_yard(exprtoks).unwrap();
        let expression = build_syntax_tree(exprtoks).unwrap();
        let mut environment :HashMap<String, i32>= HashMap::new();
        let result = evaluate(&expression, &mut environment).unwrap();
        assert_eq!(result, 23);
    }
    #[test]
    fn eval_assignment(){
        let tokens = lexer::Tokens::get_tokens("age = 1 + 22/2 * 2".to_string());
        let exprtoks = lexer::Tokens::create_expression_tokens(tokens).unwrap();
        let exprtoks = shunting_yard(exprtoks).unwrap();
        let expression = build_syntax_tree(exprtoks).unwrap();
        let mut environment :HashMap<String, i32>= HashMap::new();
        let _ = evaluate(&expression, &mut environment).unwrap();
        let tokens = lexer::Tokens::get_tokens("age".to_string());
        let exprtoks = lexer::Tokens::create_expression_tokens(tokens).unwrap();
        let exprtoks = shunting_yard(exprtoks).unwrap();
        let expression = build_syntax_tree(exprtoks).unwrap();
        let result = evaluate(&expression, &mut environment).unwrap();
        assert_eq!(result, 23);
    }
}