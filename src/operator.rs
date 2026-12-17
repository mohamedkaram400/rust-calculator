// mod operator;

pub enum Operator {
    ADD,
    SUBTRACT,
    MULTIPLY,
    DIVIDE,
}

impl Operator {
    // Converts a string slice into an Option<Operator>
    pub fn from_str(input: &str) -> Option<Self> {
        match input {
            "+" => Some(Self::ADD),
            "-" => Some(Self::SUBTRACT),
            "*" => Some(Self::MULTIPLY),
            "/" => Some(Self::DIVIDE),
            _ => None,
        }
    }
}