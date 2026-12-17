mod core;
mod error;
mod parser;
mod run;
mod tokenizer;

pub use crate::core::{Column, DataType, Table, Value};
pub use crate::error::SqlError;
pub use crate::parser::{Statement, parse};
pub use crate::run::Database;
pub use crate::tokenizer::tokenize;

pub fn execute(sql: &str, database: &mut Database) -> Result<String, SqlError> {
    let tokens = tokenize(sql)?;
    let statement = parse(&tokens)?;
    let result = database.run(statement)?;
    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_all_query() {
        let mut table = Table::create(
            "users".to_string(),
            vec![Column {
                name: "id".to_string(),
                data_type: DataType::Int,
            }],
        );
        assert!(table.insert(vec![Value::Int(1)]).is_ok());

        let mut database = Database {
            tables: vec![table],
        };

        let Ok(output) = execute("select * from users", &mut database) else {
            panic!("Got error on select ");
        };

        assert_eq!(output, "id(Int)\n1\n");
    }

    #[test]
    fn create_then_select_query() {
        let mut database = Database { tables: vec![] };

        let Ok(created) = execute("CREATE TABLE PETS ( id INT, name TEXT);", &mut database) else {
            panic!("Got error on create pets");
        };
        let Ok(selected) = execute("select * from pets", &mut database) else {
            panic!("Got error on select")
        };

        assert_eq!(created, "table 'PETS' created");
        assert_eq!(selected, "id(Int) | name(Text)\n");
    }

    #[test]
    fn create_insert_select_query() {
        let mut database = Database::default();

        assert!(execute("CREATE TABLE pets (id INT, name TEXT);", &mut database).is_ok());
        let Ok(inserted) = execute("INSERT INTO pets VALUES (1, 'Toby');", &mut database) else {
            panic!("Got error on insert");
        };
        let Ok(selected) = execute("select * from pets", &mut database) else {
            panic!("Got error on select");
        };

        assert_eq!(inserted, "1 row inserted");
        assert_eq!(selected, "id(Int) | name(Text)\n1 | Toby\n");
    }
}
