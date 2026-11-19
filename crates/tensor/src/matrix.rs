#[derive(Debug, PartialEq)]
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

        let output_len = s_rows
            .checked_mul(o_cols)
            .ok_or_else(|| String::from("Matrix dimensionsoverflow!"))?;

        let mut result: Vec<f32> = vec![0.0; output_len];

        for i in 0..s_rows{
 
            let row = &self.data[i * s_cols .. (i + 1) * s_cols];


            for (k, &v) in row.iter().enumerate(){
                for j in 0..o_cols {
                    result[i * o_cols + j] += v * other.data[k * o_cols + j];
                }
            }
        }
        
        Matrix::from_vec(s_rows, o_cols, result)
    }


    pub fn matmul1(&self, other: &Matrix) -> Result<Matrix, String>{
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

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn matmul_rectangular_matrices(){
        let a = Matrix::from_vec(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
        let b = Matrix::from_vec(3, 2, vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0]).unwrap();

        let result = a.matmul(&b).unwrap();

        assert_eq!(result.rows, 2);
        assert_eq!(result.columns, 2);
        assert_eq!(result.data,vec![58.0, 64.0, 139.0, 154.0]);
    }


    #[test]
    fn matmul_rejects_incompatible_shapes() {
        let a = Matrix::from_vec(2, 3, vec![1.0; 6]).unwrap();
        let b = Matrix::from_vec(2, 2, vec![1.0; 4]).unwrap();

        assert!(a.matmul(&b).is_err());
    }


    #[test]
    fn matmul_identity_multiplication(){
        let a = Matrix::from_vec(3, 2, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
        let b = Matrix::from_vec(2, 1, vec![4.0, 7.0]).unwrap();
        let i = Matrix::from_vec(2, 2, vec![1.0, 0.0, 0.0, 1.0]).unwrap();

        assert_eq!(a.matmul(&i).unwrap(), a);
        assert_eq!(i.matmul(&b).unwrap(), b);
    }


    #[test]
    fn matmul_zeros_multiplication(){
        let a = Matrix::from_vec(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        let z = Matrix::from_vec(2, 2, vec![0.0;4]).unwrap();

        assert_eq!(a.matmul(&z).unwrap(), z);
        assert_eq!(z.matmul(&a).unwrap(), z);
    }


    #[test]
    fn matmul_preserves_rectangular_output_shape() {
        let a = Matrix::from_vec(2, 1, vec![2.0, 3.0]).unwrap();
        let b = Matrix::from_vec(1, 3, vec![4.0, 5.0, 6.0]).unwrap();

        let result = a.matmul(&b).unwrap();

        assert_eq!(result.rows, 2);
        assert_eq!(result.columns, 3);
        assert_eq!(result.data, vec![8.0, 10.0, 12.0, 12.0, 15.0, 18.0]);
    }
}
