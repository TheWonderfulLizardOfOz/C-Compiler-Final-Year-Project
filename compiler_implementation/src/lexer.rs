/* use regex::Regex;
use std::collections::HashMap; */
use std::iter::Peekable;
use std::process;
use std::str::Chars;

#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    Constant(Constants),
    Identifier(String),
    Punctuator(Punctuators),
    Eof,
    Keyword(Keywords),
    TokenError, // If token is invalid
}

#[derive(Debug,PartialEq, Eq)]
pub enum Keywords {
   StorageClassSpecifier(StorageClassSpecifiers),
   Return,
   TypeSpecifier(TypeSpecifiers),
}

#[derive(Debug, PartialEq, Eq)]
pub enum TypeSpecifiers {
    Int,
    Void,
}

#[derive(Debug, PartialEq, Eq)]
pub enum StorageClassSpecifiers {
    Typedef,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Constants {
    Integer(IntegerConstant), // Future would have floating enumeration etc..
}

#[derive(Debug, PartialEq, Eq)]
pub enum IntegerConstant {
    DecimalConstant(u128),
    // Future has otpionl integer suffix
}

#[derive(Debug, PartialEq, Eq)]
pub enum Punctuators {   
    Plus,
    SemiColon,
    LeftCurlyBrace,
    RightCurlyBrace,
    LeftBracket,
    RightBracket,
    Equals,
    Comma,
    ForwardSlash,
    Minus,
    Star,
    Increment,
    Decrement,
}

pub struct Lexer<'a> {
    input_file: &'a str,
    char_iterator: Peekable<Chars<'a>>,
    line_number: u128,
}

// 'a avoids copying the string
impl<'a> Lexer<'a> {
    pub fn new(input_file: &'a str) -> Self {
        let lexer = Lexer {
            input_file,
            char_iterator: input_file.chars().peekable(),
            line_number : 1,
        };

        return lexer;
    }

    pub fn print_input(&mut self) {
        println!("{}", self.input_file);
    }

    fn possible_identifier_state(&mut self, mut cur_lexeme: String) -> Token {
        use Keywords::*;
        use TypeSpecifiers::*;
        use StorageClassSpecifiers::*;
        let token;
        while self.char_iterator.peek().map_or(false, |c| c.is_alphanumeric() || *c == '_') {
            cur_lexeme.push(self.char_iterator.next().unwrap());
        }

        match cur_lexeme.as_str() {
            "int"     => token = Token::Keyword(TypeSpecifier(Int)),
            "void"    => token = Token::Keyword(TypeSpecifier(Void)),
            "return"  => token = Token::Keyword(Return),
            "typedef" => token = Token::Keyword(StorageClassSpecifier(Typedef)),
            _         => token = Token::Identifier(cur_lexeme),
        }
        
        return token
    }

    fn number_state(&mut self, mut cur_lexeme: String) -> Token {
        use Constants::*;
        use IntegerConstant::*;
        while self.char_iterator.peek().map_or(false, |c| c.is_digit(10)) {
             cur_lexeme.push(self.char_iterator.next().unwrap());
        }
        if self.char_iterator.peek().map_or(false, |c| c.is_alphabetic()) {
            // Error state : e.g. 1011aaaa is not valid
            cur_lexeme.push(self.char_iterator.next().unwrap());
            eprintln!("Error on line {} unexpected lexeme {}", self.line_number, cur_lexeme);
            process::exit(1);
        }
        return Token::Constant(Integer(DecimalConstant(cur_lexeme.parse::<u128>().unwrap())));
    }

    pub fn get_next_token(&mut self) -> Token {
        use Token::*;
        use Punctuators::*;
        let mut cur_lexeme = String::from("");
        let token;

        // find next non whitespace
        while self.char_iterator.peek().map_or(false, |c| c.is_whitespace()) {
            if self.char_iterator.peek().map_or(false, |c| *c == '\n') {
                self.line_number += 1;
            }
            self.char_iterator.next();
        }

        if self.char_iterator.peek().is_none() {
            return Eof;
        }

        let first_char = self.char_iterator.next().unwrap();
        cur_lexeme.push(first_char);

        if first_char.is_alphabetic() || first_char == '_' {
            return self.possible_identifier_state(cur_lexeme);
            
        } else if first_char.is_digit(10) {
            return self.number_state(cur_lexeme)
        }

        match cur_lexeme.as_str() {
            "}" => token = Punctuator(RightCurlyBrace),
            "{" => token = Punctuator(LeftCurlyBrace),
            ";" => token = Punctuator(SemiColon),
            "+" => {
                    if self.char_iterator.peek().map_or(false, |c| *c == '+') {
                        token = Punctuator(Increment);
                    } else {
                        token = Punctuator(Plus)
                    }
                },
            ")" => token = Punctuator(LeftBracket),
            "(" => token = Punctuator(RightBracket),
            "=" => token = Punctuator(Equals),
            "," => token = Punctuator(Comma),
            "-" => {
                    if self.char_iterator.peek().map_or(false, |c| *c == '-') {
                        token = Punctuator(Decrement);
                    } else {
                        token = Punctuator(Minus);
                    }
                },
            "/" => token = Punctuator(ForwardSlash),
            "*" => token = Punctuator(Star),
            _   => {
                eprintln!("Error! Unexpected lexeme {} on line {}", cur_lexeme, self.line_number);
                process::exit(1);
            },                    
        }
        // Also return line number
        return token;
    }
}
