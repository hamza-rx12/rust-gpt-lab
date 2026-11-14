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


    pub fn matmul(&self, other: &Matrix) -> Result<Matrix, String>{
        let (s_rows, s_cols) = (self.rows, self.columns);
        let (o_rows, o_cols) = (other.rows, other.columns);

        if s_cols != o_rows{
            return Err(format!("Uncompatible multiplication of size ({},{}) with size ({},{})", s_rows, s_cols, o_rows, o_cols));
        }

        let mut result: Vec<f32> = Vec::new();

        for i in 0..s_rows{
 
            let row = &self.data[i * s_cols .. (i + 1) * s_cols]; 

            for j in 0..o_cols{

                let mut element = 0.0;

                for (k, v) in row.iter().enumerate(){
                    element += *v * other.data[j + k * o_cols]
                }

                result.push(element);

            }
        }

        Matrix::from_vec(s_rows, o_cols, result)
    }

}

// let o_column = other.data.iter().skip(other.rows).copied().collect();

// 
//  1  2      1  2  3
//  3  4      4  5  5
//
//
