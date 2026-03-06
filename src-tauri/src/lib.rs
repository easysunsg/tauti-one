use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CalcResult {
    pub result: String,
}

#[derive(Debug)]
enum Token {
    Number(f64),
    Add,
    Subtract,
    Multiply,
    Divide,
    LParen,
    RParen,
}

struct Lexer {
    input: Vec<char>,
    pos: usize,
}

impl Lexer {
    fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    fn next_token(&mut self) -> Option<Token> {
        while self.pos < self.input.len() {
            let ch = self.input[self.pos];

            if ch.is_whitespace() {
                self.pos += 1;
                continue;
            }

            if ch.is_ascii_digit() || ch == '.' {
                return self.read_number();
            }

            self.pos += 1;
            return match ch {
                '+' => Some(Token::Add),
                '-' => Some(Token::Subtract),
                '*' => Some(Token::Multiply),
                '/' => Some(Token::Divide),
                '(' => Some(Token::LParen),
                ')' => Some(Token::RParen),
                _ => None,
            };
        }
        None
    }

    fn read_number(&mut self) -> Option<Token> {
        let mut num_str = String::new();
        let mut has_dot = false;

        while self.pos < self.input.len() {
            let ch = self.input[self.pos];
            if ch.is_ascii_digit() {
                num_str.push(ch);
                self.pos += 1;
            } else if ch == '.' && !has_dot {
                has_dot = true;
                num_str.push(ch);
                self.pos += 1;
            } else {
                break;
            }
        }

        num_str.parse::<f64>().ok().map(Token::Number)
    }
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn parse(&mut self) -> Result<f64, String> {
        let result = self.parse_expression()?;
        if self.pos < self.tokens.len() {
            return Err("Unexpected token".to_string());
        }
        Ok(result)
    }

    fn parse_expression(&mut self) -> Result<f64, String> {
        self.parse_addition()
    }

    fn parse_addition(&mut self) -> Result<f64, String> {
        let mut left = self.parse_multiplication()?;

        while self.pos < self.tokens.len() {
            match &self.tokens[self.pos] {
                Token::Add => {
                    self.pos += 1;
                    let right = self.parse_multiplication()?;
                    left += right;
                }
                Token::Subtract => {
                    self.pos += 1;
                    let right = self.parse_multiplication()?;
                    left -= right;
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_multiplication(&mut self) -> Result<f64, String> {
        let mut left = self.parse_unary()?;

        while self.pos < self.tokens.len() {
            match &self.tokens[self.pos] {
                Token::Multiply => {
                    self.pos += 1;
                    let right = self.parse_unary()?;
                    left *= right;
                }
                Token::Divide => {
                    self.pos += 1;
                    let right = self.parse_unary()?;
                    if right == 0.0 {
                        return Err("Division by zero".to_string());
                    }
                    left /= right;
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        if self.pos < self.tokens.len() {
            match &self.tokens[self.pos] {
                Token::Subtract => {
                    self.pos += 1;
                    let value = self.parse_primary()?;
                    Ok(-value)
                }
                _ => self.parse_primary(),
            }
        } else {
            Err("Unexpected end of input".to_string())
        }
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        if self.pos >= self.tokens.len() {
            return Err("Unexpected end of input".to_string());
        }

        match &self.tokens[self.pos] {
            Token::Number(n) => {
                self.pos += 1;
                Ok(*n)
            }
            Token::LParen => {
                self.pos += 1;
                let value = self.parse_expression()?;
                if self.pos >= self.tokens.len() {
                    return Err("Missing closing parenthesis".to_string());
                }
                match &self.tokens[self.pos] {
                    Token::RParen => {
                        self.pos += 1;
                        Ok(value)
                    }
                    _ => Err("Expected closing parenthesis".to_string()),
                }
            }
            _ => Err("Unexpected token".to_string()),
        }
    }
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut lexer = Lexer::new(input);
    let mut tokens = Vec::new();

    while let Some(token) = lexer.next_token() {
        tokens.push(token);
    }

    if tokens.is_empty() {
        return Err("Empty expression".to_string());
    }

    Ok(tokens)
}

fn calculate(expression: &str) -> Result<f64, String> {
    let tokens = tokenize(expression)?;
    let mut parser = Parser::new(tokens);
    parser.parse()
}

fn format_result(value: f64) -> String {
    if value.is_nan() {
        return "Error".to_string();
    }
    if value.is_infinite() {
        return "Infinity".to_string();
    }
    if value.fract() == 0.0 && value.abs() < 1e15 {
        return (value as i64).to_string();
    }
    let formatted = format!("{:.10}", value);
    formatted
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

#[tauri::command]
fn calculate_cmd(expression: String) -> String {
    match calculate(&expression) {
        Ok(result) => format_result(result),
        Err(e) => e,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_addition() {
        assert_eq!(calculate("1+1").unwrap(), 2.0);
        assert_eq!(calculate("10+20").unwrap(), 30.0);
    }

    #[test]
    fn test_simple_subtraction() {
        assert_eq!(calculate("5-3").unwrap(), 2.0);
        assert_eq!(calculate("10-20").unwrap(), -10.0);
    }

    #[test]
    fn test_simple_multiplication() {
        assert_eq!(calculate("3*4").unwrap(), 12.0);
        assert_eq!(calculate("0*5").unwrap(), 0.0);
    }

    #[test]
    fn test_simple_division() {
        assert_eq!(calculate("10/2").unwrap(), 5.0);
        assert_eq!(calculate("15/4").unwrap(), 3.75);
    }

    #[test]
    fn test_order_of_operations() {
        assert_eq!(calculate("2+3*4").unwrap(), 14.0);
        assert_eq!(calculate("10-2*3").unwrap(), 4.0);
        assert_eq!(calculate("20/4+3").unwrap(), 8.0);
    }

    #[test]
    fn test_parentheses() {
        assert_eq!(calculate("(1+2)*3").unwrap(), 9.0);
        assert_eq!(calculate("2*(3+4)").unwrap(), 14.0);
        assert_eq!(calculate("(10+5)/(2+3)").unwrap(), 3.0);
    }

    #[test]
    fn test_complex_expressions() {
        assert_eq!(calculate("(1+2)*3+4").unwrap(), 13.0);
        assert_eq!(calculate("((1+2)*3)+((4*5)/2)").unwrap(), 19.0);
        assert_eq!(calculate("1+2*3-4/2").unwrap(), 5.0);
    }

    #[test]
    fn test_negative_numbers() {
        assert_eq!(calculate("-5+3").unwrap(), -2.0);
        assert_eq!(calculate("-5*-3").unwrap(), 15.0);
        assert_eq!(calculate("(-5+3)*2").unwrap(), -4.0);
    }

    #[test]
    fn test_decimal_numbers() {
        assert_eq!(calculate("1.5+2.5").unwrap(), 4.0);
        assert_eq!(calculate("3.14*2").unwrap(), 6.28);
    }

    #[test]
    fn test_division_by_zero() {
        let result = calculate("5/0");
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Division by zero");
    }

    #[test]
    fn test_invalid_expressions() {
        assert!(calculate("").is_err());
        assert!(calculate("++1").is_err());
        assert!(calculate("(1+2").is_err());
        assert!(calculate("1+2)").is_err());
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![calculate_cmd])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
