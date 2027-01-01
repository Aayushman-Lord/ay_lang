// ###########
// Error stuff
// ###########

pub enum ErrorType {
    UnexpectedError,
    SyntaxError,
    RuntimeError,
}

impl std::fmt::Display for ErrorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorType::UnexpectedError => write!(f, "Unexpected Error"),
            ErrorType::SyntaxError => write!(f, "Syntax Error"),
            ErrorType::RuntimeError => write!(f, "Runtime Error"),
        }
    }
}

pub struct AyError {
    pub error_type: ErrorType,
    pub message: String,
    pub line_number: usize,
    pub line: String,
}

pub fn render_error(err: AyError) {
    println!("{}: {}", err.error_type, err.message);
    println!();
    let line_size = err.line.len();
    let number_size = err.line_number.to_string().len();
    println!("{}| {}", err.line_number + 1, err.line);

    print!(" ");
    for mut _j in 0..number_size {
        print!(" ");
        _j += 1;
    }

    print!(" ");
    for mut _i in 0..line_size {
        print!("^");
        _i += 1;
    }
    println!();
    println!();
}
