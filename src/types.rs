use std::{collections::HashSet};

// the basic type of data in a column
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum DataType {
    Float,
    Text,
    Boolean,
    Integer,
}

// the value this column will save
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Text(String),
    Null,
}

#[derive(Debug, Clone, PartialEq)]
// the column struct
pub struct Column {
    pub name: String,
    pub data_type: DataType,
    pub allow_null: bool,
}

// the table info
#[derive(Debug, Clone, PartialEq)]
pub struct Schema {
    pub name: String,
    pub columns: Vec<Column>,
    pub primary_key: usize,
}

// to save the value of columns
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub values: Vec<Value>,
}

impl Value {
    pub fn data_type(&self) -> Option<DataType> {
        match self {
            Value::Integer(_) => Some(DataType::Integer),
            Value::Float(_) => Some(DataType::Float),
            Value::Text(_) => Some(DataType::Text),
            Value::Boolean(_) => Some(DataType::Boolean),
            Value::Null => None,
        }
    }
}

impl Schema {
    pub fn validate(&self) -> Result<(), String> {
        // the errors when I need to validate the schema of the table
        // name, columns cannot be empty for a table
        if self.name.is_empty() || self.columns.is_empty() {
            return Err(
                "the name cannot be empty and the columns need to be greater than zero."
                    .to_string(),
            );
        }
        // using a hashset to store all the values
        let mut name_set = HashSet::new();
        for i in 0..self.columns.len() {
            if self.columns[i].name.is_empty() {
                return Err("the column name is empty".to_string());
            }
            if name_set.contains(&self.columns[i].name) {
                return Err("Cannot have two columns with the same name".to_string());
            }
            name_set.insert(&self.columns[i].name);
        }

        let len = self.columns.len();
        if self.primary_key >= len {
            return Err("The primary key is invalid.".to_string());
        }
        if self.columns[self.primary_key].data_type != DataType::Integer {
            return Err("Cannot have a non Integer primary key.".to_string());
        }
        if self.columns[self.primary_key].allow_null {
            return Err("Cannot have a nullable primary key.".to_string());
        }

        return Ok(());
    }

    pub fn validate_row(&self, row: &Row) -> Result<(), String> {
        if row.values.len() != self.columns.len() {
            return Err(format!(
                "Unsufficient arguments passed, expected {:?}, found only {:?}",
                self.columns.len(),
                row.values.len()
            ));
        }

        for i in 0..self.columns.len() {
          match row.values[i].data_type() {
            None => {
              if !self.columns[i].allow_null {
                return Err(format!("Found null value in a non-nullable column {:?}", self.columns[i].name));
              }
            }
            Some(value) => {
              if value != self.columns[i].data_type {
                return Err(format!("Expected datatype {:?}, found {:?} in {:?}", self.columns[i].data_type, value, self.columns[i].name));
              }
            }
          }
        }

        return Ok(());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper so we don't repeat the same schema in every test
    fn sample_schema() -> Schema {
        Schema {
            name: "students".to_string(),
            columns: vec![
                Column {
                    name: "id".to_string(),
                    data_type: DataType::Integer,
                    allow_null: false,
                },
                Column {
                    name: "name".to_string(),
                    data_type: DataType::Text,
                    allow_null: false,
                },
                Column {
                    name: "marks".to_string(),
                    data_type: DataType::Integer,
                    allow_null: true,
                },
            ],
            primary_key: 0,
        }
    }

    #[test]
    fn test_value_data_type() {
        assert_eq!(Value::Integer(42).data_type(), Some(DataType::Integer));
        assert_eq!(Value::Float(3.14).data_type(), Some(DataType::Float));
        assert_eq!(Value::Text("hi".to_string()).data_type(), Some(DataType::Text));
        assert_eq!(Value::Boolean(true).data_type(), Some(DataType::Boolean));
        assert_eq!(Value::Null.data_type(), None);
    }

    #[test]
    fn test_valid_schema() {
        assert!(sample_schema().validate().is_ok());
    }

    #[test]
    fn test_invalid_schemas() {
        // Empty table name
        let mut s = sample_schema();
        s.name = "".to_string();
        assert!(s.validate().is_err());

        // No columns
        let mut s = sample_schema();
        s.columns.clear();
        assert!(s.validate().is_err());

        // Empty column name
        let mut s = sample_schema();
        s.columns[1].name = "".to_string();
        assert!(s.validate().is_err());

        // Duplicate column name
        let mut s = sample_schema();
        s.columns[1].name = "id".to_string();
        assert!(s.validate().is_err());

        // Primary key out of bounds
        let mut s = sample_schema();
        s.primary_key = 3;
        assert!(s.validate().is_err());

        // Non-Integer primary key
        let mut s = sample_schema();
        s.primary_key = 1; // "name" is Text
        assert!(s.validate().is_err());

        // Nullable primary key
        let mut s = sample_schema();
        s.columns[0].allow_null = true;
        assert!(s.validate().is_err());
    }

    #[test]
    fn test_valid_rows() {
        let schema = sample_schema();

        let r1 = Row {
            values: vec![
                Value::Integer(1),
                Value::Text("Alex".to_string()),
                Value::Integer(90),
            ],
        };
        assert!(schema.validate_row(&r1).is_ok());

        // Null in a nullable column ("marks")
        let r2 = Row {
            values: vec![
                Value::Integer(2),
                Value::Text("John".to_string()),
                Value::Null,
            ],
        };
        assert!(schema.validate_row(&r2).is_ok());
    }

    #[test]
    fn test_invalid_rows() {
        let schema = sample_schema();

        // Too few values
        let too_few = Row {
            values: vec![Value::Integer(1), Value::Text("Alex".to_string())],
        };
        assert!(schema.validate_row(&too_few).is_err());

        // Too many values
        let too_many = Row {
            values: vec![
                Value::Integer(1),
                Value::Text("Alex".to_string()),
                Value::Integer(90),
                Value::Boolean(true),
            ],
        };
        assert!(schema.validate_row(&too_many).is_err());

        // Null in non-nullable column ("name")
        let bad_null = Row {
            values: vec![Value::Integer(1), Value::Null, Value::Integer(90)],
        };
        assert!(schema.validate_row(&bad_null).is_err());

        // Type mismatch ("marks" expects Integer, gets Text)
        let wrong_type = Row {
            values: vec![
                Value::Integer(1),
                Value::Text("Alex".to_string()),
                Value::Text("ninety".to_string()),
            ],
        };
        assert!(schema.validate_row(&wrong_type).is_err());
    }
}