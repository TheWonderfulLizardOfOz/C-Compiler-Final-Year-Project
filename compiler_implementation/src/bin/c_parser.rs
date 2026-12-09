use compiler_implementation::parser::Parser;
use compiler_implementation::lexer::Lexer;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Erro: Please provide a file path.");
        std::process::exit(1);
    }

    let file_path = &args[1];
    let contents = fs::read_to_string(file_path).expect("Should have been able to read file");
    let lexer = Lexer::new(&contents);
    let mut parser = Parser::new(lexer);
    parser.print_cur_token();
    parser.parse_translation_unit();
}
