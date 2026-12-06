fn main(){
    let mut data = std::fs::read("hi2.zip").unwrap(); //Vec<u8>
    println!("{}", data.len());

    let sr_as_utf8 = String::from_utf8_lossy(&data[30..36]);

    println!("{}", sr_as_utf8);

    data[30] = b'm'; 

    std::fs::write("our.zip", &data).unwrap();

    data = std::fs::read("our.zip").unwrap();
    println!("{}",String::from_utf8_lossy(&data[30..36]))

}