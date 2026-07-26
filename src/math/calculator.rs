use evalexr::*;

pub enum MathError {
    InvalidExpression(String),
}

impl std::fmt::Display for MathError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            MathError::InvalidExpression(msg) => write!(f, "Invalid expression: {}", msg),
        }
    }
}

pub fn evaluate(expr: &str) -> Result<f64, MathError> {
    eval_number(expr).map_err(|e| MathError::InvalidExpression(e.to_string()));

    todo!()
}
