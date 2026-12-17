use std::fmt;

use crate::SqlError;

#[derive(PartialEq, Clone, Debug)]
pub enum DataType {
    Int,
    Float,
    Text,
    Bool,
}

impl fmt::Display for DataType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let dt = match self {
            DataType::Int => "Int",
            DataType::Float => "Float",
            DataType::Text => "Text",
            DataType::Bool => "Bool",
        };
        write!(f, "{}", dt)
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Null,
    Int(i64),
    Float(f64),
    Text(String),
    Bool(bool),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Null => write!(f, "NULL"),
            Value::Int(i) => write!(f, "{}", i),
            Value::Float(x) => write!(f, "{}", x),
            Value::Text(s) => write!(f, "{}", s),
            Value::Bool(b) => write!(f, "{}", b),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Column {
    pub name: String,
    pub data_type: DataType,
}

impl fmt::Display for Column {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}({})", self.name, self.data_type)
    }
}

#[derive(Clone)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Value>>,
}

impl Value {
    fn data_type(&self) -> Option<DataType> {
        match self {
            Value::Null => None,
            Value::Int(_) => Some(DataType::Int),
            Value::Float(_) => Some(DataType::Float),
            Value::Text(_) => Some(DataType::Text),
            Value::Bool(_) => Some(DataType::Bool),
        }
    }
}

impl Table {
    pub fn create(name: String, columns: Vec<Column>) -> Table {
        Table {
            name,
            columns,
            rows: Vec::new(),
        }
    }

    pub fn insert(&mut self, mut row: Vec<Value>) -> Result<(), SqlError> {
        if row.len() != self.columns.len() {
            return Err(SqlError::ColumnCountMismatch {
                expected: self.columns.len(),
                got: row.len(),
            });
        }
        for (value, col) in row.iter_mut().zip(&self.columns) {
            if let Value::Int(i) = *value
                && col.data_type == DataType::Float
            {
                *value = Value::Float(i as f64);
            }
        }
        for (r, col) in row.iter().zip(self.columns.iter()) {
            if let Some(row_type) = r.data_type()
                && row_type != col.data_type
            {
                return Err(SqlError::TypeMismatch {
                    column: col.name.clone(),
                    expected: col.data_type.clone(),
                    got: row_type,
                });
            }
        }
        self.rows.push(row);
        Ok(())
    }

    /// An empty `columns` means all of them (`SELECT *`).
    pub fn select(
        &self,
        columns: &[String],
        distinct: bool,
    ) -> Result<(Vec<Column>, Vec<Vec<Value>>), SqlError> {
        let (selected, mut rows) = if columns.is_empty() {
            (self.columns.clone(), self.rows.clone())
        } else {
            self.project(columns)?
        };
        if distinct {
            let mut unique: Vec<Vec<Value>> = Vec::new();
            for row in rows {
                if !unique.contains(&row) {
                    unique.push(row);
                }
            }
            rows = unique;
        }
        Ok((selected, rows))
    }

    fn project(&self, columns: &[String]) -> Result<(Vec<Column>, Vec<Vec<Value>>), SqlError> {
        let mut positions = Vec::new();
        let mut selected = Vec::new();
        for wanted in columns {
            let (position, column) = self
                .columns
                .iter()
                .enumerate()
                .find(|(_, c)| c.name.eq_ignore_ascii_case(wanted))
                .ok_or_else(|| SqlError::ColumnNotFound {
                    name: wanted.clone(),
                })?;
            positions.push(position);
            selected.push(column.clone());
        }
        let rows = self
            .rows
            .iter()
            .map(|row| {
                positions
                    .iter()
                    .filter_map(|&i| row.get(i).cloned())
                    .collect()
            })
            .collect();
        Ok((selected, rows))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn users_table() -> Table {
        let columns = vec![
            Column {
                name: "id".to_string(),
                data_type: DataType::Int,
            },
            Column {
                name: "name".to_string(),
                data_type: DataType::Text,
            },
        ];

        Table::create("users".to_string(), columns)
    }

    #[test]
    fn new_table() {
        let columns = vec![
            Column {
                name: "id".to_string(),
                data_type: DataType::Int,
            },
            Column {
                name: "name".to_string(),
                data_type: DataType::Text,
            },
        ];

        let table = Table::create("users".to_string(), columns.clone());
        assert_eq!(table.name, "users");
        assert_eq!(table.columns, columns);
    }

    #[test]
    fn insert() {
        let mut table = users_table();

        let result = table.insert(vec![Value::Int(1), Value::Text("Ana".to_string())]);

        assert_eq!(result, Ok(()));
        assert_eq!(table.rows.len(), 1);
    }

    #[test]
    fn insert_wrong_column_number() {
        let mut table = users_table();

        let result = table.insert(vec![Value::Int(1)]);

        assert_eq!(
            result,
            Err(SqlError::ColumnCountMismatch {
                expected: 2,
                got: 1
            })
        );
        assert_eq!(table.rows.len(), 0);
    }

    #[test]
    fn insert_int_into_float() {
        let mut table = Table::create(
            "scores".to_string(),
            vec![Column {
                name: "score".to_string(),
                data_type: DataType::Float,
            }],
        );

        assert_eq!(table.insert(vec![Value::Int(2)]), Ok(()));
        assert_eq!(table.rows, vec![vec![Value::Float(2.0)]]);
    }

    #[test]
    fn insert_wrong_data_type() {
        let mut table = users_table();

        let result = table.insert(vec![
            Value::Text("1".to_string()),
            Value::Text("Ana".to_string()),
        ]);

        assert_eq!(
            result,
            Err(SqlError::TypeMismatch {
                column: "id".to_string(),
                expected: DataType::Int,
                got: DataType::Text
            })
        );
        assert_eq!(table.rows.len(), 0);
    }

    fn filled_table() -> Table {
        let mut table = users_table();
        for (id, name) in [(1, "Ana"), (2, "Ana"), (1, "Ana")] {
            let row = vec![Value::Int(id), Value::Text(name.to_string())];
            assert_eq!(table.insert(row), Ok(()));
        }
        table
    }

    #[test]
    fn select_all_columns() {
        let table = filled_table();

        let result = table.select(&[], false);

        assert_eq!(result, Ok((table.columns.clone(), table.rows.clone())));
    }

    #[test]
    fn select_columns_in_order() {
        let table = filled_table();

        let result = table.select(&["NAME".to_string(), "id".to_string()], false);

        let Ok((columns, rows)) = result else {
            panic!("expected rows");
        };
        let names: Vec<&str> = columns.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, vec!["name", "id"]);
        assert_eq!(
            rows.first(),
            Some(&vec![Value::Text("Ana".to_string()), Value::Int(1)])
        );
        assert_eq!(rows.len(), 3);
    }

    #[test]
    fn select_distinct() {
        let table = filled_table();

        let all = table.select(&[], true).map(|(_, rows)| rows.len());
        let names = table
            .select(&["name".to_string()], true)
            .map(|(_, rows)| rows);

        assert_eq!(all, Ok(2));
        assert_eq!(names, Ok(vec![vec![Value::Text("Ana".to_string())]]));
    }

    #[test]
    fn select_unknown_column() {
        let result = users_table().select(&["age".to_string()], false);

        assert_eq!(
            result,
            Err(SqlError::ColumnNotFound {
                name: "age".to_string()
            })
        );
    }
}
