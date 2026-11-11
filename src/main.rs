use tensor::Matrix;

fn main() {
    
    let m1 = match Matrix::from_vec(2, 3, vec![1.0,2.0,3.0,4.0,5.0,6.0]){
        Ok(matrix) => matrix,
        Err(message) => {
            println!("{}", message);
            return;
        }
    };

    println!("{:?}", m1);

    let (row, column) = (3, 2);

    match m1.get(row, column){
        Some(value) => println!("element at ({row},{column}): {value}"),
        None => println!("Invalid coordinates ({row},{column}).")
    }
}
