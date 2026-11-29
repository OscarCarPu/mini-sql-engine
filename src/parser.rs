use crate::tokenizer::Token;
use crate::{Column, SqlError, Value};

#[derive(Debug, PartialEq)]
pub enum Statement {
    SelectAll,
    CreateTable { name: String, columns: Vec<Column> },
    Insert { table: String, values: Vec<Value> },
}

pub fn parse(tokens: &[Token]) -> Result<Statement, SqlError> {
    let tokens = match tokens {
        [rest @ .., Token::Semicolon] => rest,
        _ => tokens,
    };
    match tokens {
        [Token::Select, Token::Star] => Ok(Statement::SelectAll),
        [Token::Create, Token::Table, rest @ ..] => parse_create(rest),
        [
            Token::Insert,
            Token::Into,
            Token::Ident(table),
            Token::Values,
            rest @ ..,
        ] => parse_insert(table, rest),
        _ => Err(SqlError::UnsupportedQuery),
    }
}

fn parse_value(tokens: &[Token]) -> Result<Value, SqlError> {
    match tokens {
        [Token::Int(int)] => Ok(Value::Int(*int)),
        [Token::Float(float)] => Ok(Value::Float(*float)),
        [Token::Bool(bool)] => Ok(Value::Bool(*bool)),
        [Token::Null] => Ok(Value::Null),
        [Token::Text(text)] => Ok(Value::Text(text.clone())),
        _ => Err(SqlError::InvalidValue),
    }
}

fn parse_insert(table: &str, tokens: &[Token]) -> Result<Statement, SqlError> {
    let [open, values @ .., close] = tokens else {
        return Err(SqlError::UnexpectedEnd);
    };
    if *open != Token::Open {
        return Err(SqlError::ExpectedOpenParam {
            found: open.to_string(),
        });
    }
    if *close != Token::Close {
        return Err(SqlError::ExpectedCloseParam {
            found: close.to_string(),
        });
    }
    let values = values
        .split(|token| *token == Token::Comma)
        .map(parse_value)
        .collect::<Result<Vec<Value>, SqlError>>()?;
    Ok(Statement::Insert {
        table: table.to_string(),
        values,
    })
}

fn parse_create(tokens: &[Token]) -> Result<Statement, SqlError> {
    let [name, open, defs @ .., close] = tokens else {
        return Err(SqlError::UnexpectedEnd);
    };
    let Token::Ident(name) = name else {
        return Err(SqlError::ReservedName(name.to_string()));
    };
    if *open != Token::Open {
        return Err(SqlError::ExpectedOpenParam {
            found: open.to_string(),
        });
    }
    if *close != Token::Close {
        return Err(SqlError::ExpectedCloseParam {
            found: close.to_string(),
        });
    }
    let columns = defs
        .split(|token| *token == Token::Comma)
        .map(parse_column)
        .collect::<Result<Vec<Column>, SqlError>>()?;
    if let Some(duplicated) = columns
        .iter()
        .enumerate()
        .find(|(i, c)| {
            columns
                .iter()
                .skip(i + 1)
                .any(|o| o.name.eq_ignore_ascii_case(&c.name))
        })
        .map(|(_, c)| &c.name)
    {
        return Err(SqlError::DuplicatedColumnName {
            name: duplicated.to_string(),
        });
    }
    Ok(Statement::CreateTable {
        name: name.clone(),
        columns,
    })
}

fn parse_column(tokens: &[Token]) -> Result<Column, SqlError> {
    match tokens {
        [Token::Ident(name), Token::Type(data_type)] => Ok(Column {
            name: name.clone(),
            data_type: data_type.clone(),
        }),
        _ => Err(SqlError::InvalidColumnDefinition),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::DataType;
    use crate::tokenizer::tokenize;

    fn parse_str(sql: &str) -> Result<Statement, SqlError> {
        parse(&tokenize(sql)?)
    }

    #[test]
    fn select_all() {
        assert_eq!(parse_str("SELECT *"), Ok(Statement::SelectAll));
        assert_eq!(parse_str("select *;"), Ok(Statement::SelectAll));
    }

    #[test]
    fn create_table() {
        assert_eq!(
            parse_str("CREATE TABLE users (id INT, name TEXT);"),
            Ok(Statement::CreateTable {
                name: "users".to_string(),
                columns: vec![
                    Column {
                        name: "id".to_string(),
                        data_type: DataType::Int
                    },
                    Column {
                        name: "name".to_string(),
                        data_type: DataType::Text
                    },
                ],
            })
        );
    }
    #[test]
    fn create_without_table() {
        assert_eq!(
            parse_str("CREATE users (id INT)"),
            Err(SqlError::UnsupportedQuery)
        );
    }

    #[test]
    fn unsupported() {
        assert_eq!(parse_str("* *"), Err(SqlError::UnsupportedQuery));
    }

    #[test]
    fn create_missing_open() {
        assert_eq!(
            parse_str("CREATE TABLE users id INT)"),
            Err(SqlError::ExpectedOpenParam {
                found: "id".to_string()
            })
        );
    }

    #[test]
    fn create_invalid_column() {
        assert_eq!(
            parse_str("CREATE TABLE users (id INT name TEXT)"),
            Err(SqlError::InvalidColumnDefinition)
        );
        assert_eq!(
            parse_str("CREATE TABLE users ()"),
            Err(SqlError::InvalidColumnDefinition)
        );
    }

    #[test]
    fn create_duplicated_column() {
        assert_eq!(
            parse_str("CREATE TABLE users (id INT, Id TEXT)"),
            Err(SqlError::DuplicatedColumnName {
                name: "id".to_string()
            })
        )
    }

    #[test]
    fn insert() {
        assert_eq!(
            parse_str("INSERT INTO users VALUES (1, 'Ana Maria', 3.5, TRUE, NULL);"),
            Ok(Statement::Insert {
                table: "users".to_string(),
                values: vec![
                    Value::Int(1),
                    Value::Text("Ana Maria".to_string()),
                    Value::Float(3.5),
                    Value::Bool(true),
                    Value::Null,
                ]
            })
        )
    }

    #[test]
    fn insert_unquoted_text() {
        assert_eq!(
            parse_str("INSERT INTO users VALUES (1, Ana)"),
            Err(SqlError::InvalidValue)
        );
    }

    #[test]
    fn create_reserved_null_name() {
        assert_eq!(
            parse_str("CREATE TABLE null (id INT)"),
            Err(SqlError::ReservedName("NULL".to_string()))
        );
    }

    #[test]
    fn insert_invalid_value() {
        assert_eq!(
            parse_str("INSERT INTO users VALUES (1 2)"),
            Err(SqlError::InvalidValue)
        );
    }
}
