fn main(){
    let target: String = String::from("A");

    println!("0b{:16b}", target.as_bytes()[0]);
    println!("0x{:02x}", target.as_bytes()[0]);
    println!("0b{:🥀>18b}", target.as_bytes()[0])
}