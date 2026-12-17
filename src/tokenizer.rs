use crate::core::DataType;
use crate::error::SqlError;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Token {
    Select,
    Star,
    Create,
    Insert,
    Into,
    Values,
    Open,
    Close,
    Comma,
    Semicolon,
    Table,
    From,
    Distinct,
    Type(DataType),
    Int(i64),
    Float(f64),
    Text(String),
    Bool(bool),
    Ident(String),
    Null,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let t = match self {
            Token::Select => "SELECT",
            Token::Star => "*",
            Token::Create => "CREATE",
            Token::Table => "TABLE",
            Token::From => "FROM",
            Token::Distinct => "DISTINCT",
            Token::Insert => "INSERT",
            Token::Into => "INTO",
            Token::Values => "VALUES",
            Token::Open => "(",
            Token::Close => ")",
            Token::Comma => ",",
            Token::Semicolon => ";",
            Token::Type(data_type) => return write!(f, "{}", data_type),
            Token::Text(n) => return write!(f, "'{}'", n),
            Token::Ident(n) => n,
            Token::Null => "NULL",
            Token::Int(n) => return write!(f, "{}", n),
            Token::Float(n) => return write!(f, "{}", n),
            Token::Bool(b) => return write!(f, "{}", b),
        };
        write!(f, "{}", t)
    }
}

pub fn tokenize(query: &str) -> Result<Vec<Token>, SqlError> {
    if query.matches('\'').count() % 2 == 1 {
        return Err(SqlError::UnterminatedString);
    }
    let mut tokens = Vec::new();
    for (i, part) in query.split('\'').enumerate() {
        if i % 2 == 1 {
            tokens.push(Token::Text(part.to_string()));
            continue;
        }
        let spaced = part
            .replace('(', " ( ")
            .replace(')', " ) ")
            .replace(',', " , ")
            .replace(';', " ; ");
        for word in spaced.split_whitespace() {
            tokens.push(word_token(word));
        }
    }
    Ok(tokens)
}

fn word_token(word: &str) -> Token {
    if let Ok(int) = word.parse::<i64>() {
        return Token::Int(int);
    }
    if let Ok(float) = word.parse::<f64>()
        && float.is_finite()
    {
        return Token::Float(float);
    }
    match word.to_uppercase().as_str() {
        "SELECT" => Token::Select,
        "*" => Token::Star,
        "TABLE" => Token::Table,
        "FROM" => Token::From,
        "DISTINCT" => Token::Distinct,
        "CREATE" => Token::Create,
        "INSERT" => Token::Insert,
        "INTO" => Token::Into,
        "VALUES" => Token::Values,
        "INT" => Token::Type(DataType::Int),
        "FLOAT" => Token::Type(DataType::Float),
        "TEXT" => Token::Type(DataType::Text),
        "BOOL" => Token::Type(DataType::Bool),
        "TRUE" => Token::Bool(true),
        "FALSE" => Token::Bool(false),
        "NULL" => Token::Null,
        "(" => Token::Open,
        ")" => Token::Close,
        "," => Token::Comma,
        ";" => Token::Semicolon,
        _ => Token::Ident(word.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_select_star() {
        let result = tokenize("SELECT *");

        assert_eq!(result, Ok(vec![Token::Select, Token::Star]));
    }

    #[test]
    fn tokenize_create() {
        let result = tokenize("CREATE TABLE USERS ( id INT name TEXT )");

        assert_eq!(
            result,
            Ok(vec![
                Token::Create,
                Token::Table,
                Token::Ident("USERS".to_string()),
                Token::Open,
                Token::Ident("id".to_string()),
                Token::Type(DataType::Int),
                Token::Ident("name".to_string()),
                Token::Type(DataType::Text),
                Token::Close,
            ])
        );
    }

    #[test]
    fn tokenize_create_unspaced() {
        let result = tokenize("CREATE TABLE USERS (id INT, name TEXT);");

        assert_eq!(
            result,
            Ok(vec![
                Token::Create,
                Token::Table,
                Token::Ident("USERS".to_string()),
                Token::Open,
                Token::Ident("id".to_string()),
                Token::Type(DataType::Int),
                Token::Comma,
                Token::Ident("name".to_string()),
                Token::Type(DataType::Text),
                Token::Close,
                Token::Semicolon
            ])
        )
    }

    #[test]
    fn tokenize_insert_values() {
        let result = tokenize("insert INTO users VALUES (3, 'Ana', 3.45, true);");

        assert_eq!(
            result,
            Ok(vec![
                Token::Insert,
                Token::Into,
                Token::Ident("users".to_string()),
                Token::Values,
                Token::Open,
                Token::Int(3),
                Token::Comma,
                Token::Text("Ana".to_string()),
                Token::Comma,
                Token::Float(3.45),
                Token::Comma,
                Token::Bool(true),
                Token::Close,
                Token::Semicolon
            ])
        )
    }

    #[test]
    fn tokenize_quoted_text() {
        let result = tokenize("VALUES ('Ana Maria', '123', 'select', 'null', NULL)");

        assert_eq!(
            result,
            Ok(vec![
                Token::Values,
                Token::Open,
                Token::Text("Ana Maria".to_string()),
                Token::Comma,
                Token::Text("123".to_string()),
                Token::Comma,
                Token::Text("select".to_string()),
                Token::Comma,
                Token::Text("null".to_string()),
                Token::Comma,
                Token::Null,
                Token::Close,
            ])
        )
    }

    #[test]
    fn tokenize_unterminated_string() {
        assert_eq!(tokenize("VALUES ('Ana)"), Err(SqlError::UnterminatedString));
    }

    #[test]
    fn tokenize_bool_any_case() {
        assert_eq!(
            tokenize("TRUE false True"),
            Ok(vec![
                Token::Bool(true),
                Token::Bool(false),
                Token::Bool(true)
            ])
        );
    }

    #[test]
    fn tokenize_nan_inf_are_names() {
        assert_eq!(
            tokenize("NaN inf infinity"),
            Ok(vec![
                Token::Ident("NaN".to_string()),
                Token::Ident("inf".to_string()),
                Token::Ident("infinity".to_string()),
            ])
        );
    }

    #[test]
    fn tokenize_select_distinct() {
        assert_eq!(
            tokenize("select distinct name from users"),
            Ok(vec![
                Token::Select,
                Token::Distinct,
                Token::Ident("name".to_string()),
                Token::From,
                Token::Ident("users".to_string()),
            ])
        );
    }
}
