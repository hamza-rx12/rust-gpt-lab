use tensor::Matrix;

fn main() {
    let m1 = match Matrix::from_vec(2, 3, vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.6]){
        Ok(matrix) => matrix,
        Err(message) => {
            println!("{}", message); 
            return
        }
    };

    let m2 = match Matrix::from_vec(3, 2, vec![0.7, 0.8, 0.9, 1.0, 1.1, 1.2]){
        Ok(matrix) => matrix,
        Err(message) => {
            println!("{}", message); 
            return
        }
    };

    let mul = match m1.matmul(&m2){
        Ok(matrix) => matrix,
        Err(message) => {
            println!("{}", message);
            return
        }
    };

    println!("{:?}", mul);

    // let _m3 = Matrix::from_vec(1, 2, vec![1.0]).unwrap();
}
