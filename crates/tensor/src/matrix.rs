#[derive(Debug)]
pub struct Matrix{
    rows: usize,
    columns: usize,
    data: Vec<f32>,
}

impl Matrix{
    pub fn from_vec(rows: usize, columns: usize, data: Vec<f32>) -> Result<Self,String>{
        
        let expected = match rows.checked_mul(columns) {
            Some(size) => size,
            None => return Err(String::from("Matrix dimensions overflow!"))
        };

        if data.len() != expected {
            return Err(format!("Expected {} elements, got {}", expected, data.len()));
        }

        Ok(Self{rows, columns, data})
    }

    pub fn get(&self, row: usize, column: usize) -> Option<f32>{
        if row == 0 || row > self.rows || column == 0 || column > self.columns{
            return None;
        }

        let index = (row - 1) * self.columns + (column - 1);
        
        Some(self.data[index])
    }
}
