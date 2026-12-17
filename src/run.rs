use crate::core::{Column, Table, Value};
use crate::error::SqlError;
use crate::parser::Statement;
use std::fmt;

pub enum QueryResult {
    Rows(Vec<Column>, Vec<Vec<Value>>),
    Created(Table),
    Inserted,
}

impl fmt::Display for QueryResult {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            QueryResult::Rows(columns, rows) => {
                let header: Vec<String> = columns.iter().map(|c| c.to_string()).collect();
                writeln!(f, "{}", header.join(" | "))?;
                for row in rows {
                    let cells: Vec<String> = row.iter().map(|v| v.to_string()).collect();
                    writeln!(f, "{}", cells.join(" | "))?;
                }
                Ok(())
            }
            QueryResult::Created(table) => write!(f, "table '{}' created", table.name),
            QueryResult::Inserted => write!(f, "1 row inserted"),
        }
    }
}

#[derive(Default)]
pub struct Database {
    pub tables: Vec<Table>,
}
impl Database {
    pub fn run(&mut self, statement: Statement) -> Result<QueryResult, SqlError> {
        match statement {
            Statement::Select {
                table,
                columns,
                distinct,
            } => self.select(&table, &columns, distinct),
            Statement::CreateTable { name, columns } => Ok(self.create_table(name, columns)),
            Statement::Insert { table, values } => self.insert(&table, values),
        }
    }

    fn find_table(&mut self, name: &str) -> Result<&mut Table, SqlError> {
        if self.tables.is_empty() {
            return Err(SqlError::NoTables);
        }
        self.tables
            .iter_mut()
            .find(|t| t.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| SqlError::TableNotFound {
                name: name.to_string(),
            })
    }

    fn select(
        &mut self,
        table: &str,
        columns: &[String],
        distinct: bool,
    ) -> Result<QueryResult, SqlError> {
        let (columns, rows) = self.find_table(table)?.select(columns, distinct)?;
        Ok(QueryResult::Rows(columns, rows))
    }

    fn insert(&mut self, table: &str, values: Vec<Value>) -> Result<QueryResult, SqlError> {
        self.find_table(table)?.insert(values)?;
        Ok(QueryResult::Inserted)
    }

    fn create_table(&mut self, name: String, columns: Vec<Column>) -> QueryResult {
        let table = Table::create(name, columns);
        self.tables.push(table.clone());
        QueryResult::Created(table)
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::core::DataType;

    fn users_table() -> Table {
        let mut table = Table::create(
            "users".to_string(),
            vec![
                Column {
                    name: "id".to_string(),
                    data_type: DataType::Int,
                },
                Column {
                    name: "name".to_string(),
                    data_type: DataType::Text,
                },
            ],
        );
        assert!(
            table
                .insert(vec![Value::Int(1), Value::Text("Ana".to_string())])
                .is_ok()
        );
        assert!(
            table
                .insert(vec![Value::Int(2), Value::Text("Pedro".to_string())])
                .is_ok()
        );
        table
    }

    fn select_users() -> Statement {
        Statement::Select {
            table: "USERS".to_string(),
            columns: Vec::new(),
            distinct: false,
        }
    }

    #[test]
    fn run() {
        let mut database = Database {
            tables: vec![users_table()],
        };
        let Ok(QueryResult::Rows(columns, rows)) = database.run(select_users()) else {
            panic!("expected rows");
        };

        assert_eq!(columns.len(), 2);
        assert_eq!(columns[0].name, "id");
        assert_eq!(columns[1].name, "name");

        assert_eq!(
            rows,
            vec![
                vec![Value::Int(1), Value::Text("Ana".to_string())],
                vec![Value::Int(2), Value::Text("Pedro".to_string())]
            ]
        );
    }

    #[test]
    fn run_create() {
        let mut database = Database { tables: vec![] };
        let statement = Statement::CreateTable {
            name: "pets".to_string(),
            columns: vec![
                Column {
                    name: "id".to_string(),
                    data_type: DataType::Int,
                },
                Column {
                    name: "name".to_string(),
                    data_type: DataType::Text,
                },
            ],
        };

        let Ok(QueryResult::Created(table)) = database.run(statement) else {
            panic!("expected created table");
        };

        assert_eq!(table.name, "pets");
        assert_eq!(table.columns.len(), 2);
        assert_eq!(table.columns[0].name, "id");
        assert_eq!(table.columns[1].data_type, DataType::Text);
        assert_eq!(database.tables.len(), 1);
    }

    #[test]
    fn run_select_no_tables() {
        let mut database = Database::default();
        let result = database.run(select_users());
        assert!(matches!(result, Err(SqlError::NoTables)));
    }

    #[test]
    fn run_insert() {
        let mut database = Database {
            tables: vec![users_table()],
        };
        let statement = Statement::Insert {
            table: "users".to_string(),
            values: vec![Value::Int(3), Value::Text("Luis".to_string())],
        };

        let Ok(QueryResult::Inserted) = database.run(statement) else {
            panic!("expected inserted");
        };

        assert_eq!(database.tables[0].rows.len(), 3);
        assert_eq!(
            database.tables[0].rows[2],
            vec![Value::Int(3), Value::Text("Luis".to_string())]
        );
    }

    #[test]
    fn run_insert_no_tables() {
        let mut database = Database::default();
        let statement = Statement::Insert {
            table: "users".to_string(),
            values: vec![Value::Int(1)],
        };
        assert!(matches!(database.run(statement), Err(SqlError::NoTables)));
    }

    #[test]
    fn run_insert_wrong_type() {
        let mut database = Database {
            tables: vec![users_table()],
        };
        let statement = Statement::Insert {
            table: "users".to_string(),
            values: vec![
                Value::Text("x".to_string()),
                Value::Text("Luis".to_string()),
            ],
        };
        assert!(matches!(
            database.run(statement),
            Err(SqlError::TypeMismatch { .. })
        ));
        assert_eq!(database.tables[0].rows.len(), 2);
    }

    #[test]
    fn run_unknown_table() {
        let mut database = Database {
            tables: vec![users_table()],
        };
        let statement = Statement::Insert {
            table: "pets".to_string(),
            values: vec![Value::Int(1)],
        };
        assert!(matches!(
            database.run(statement),
            Err(SqlError::TableNotFound { .. })
        ));
    }
}
