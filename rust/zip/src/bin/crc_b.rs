fn main(){
    let crc: u32 = 0xFFFFFFFF;
    let result = crc ^ b'a' as u32;
    println!("0x{:08b}", result);
    println!("{}", result & 1);

    println!("0b{:08b} and 0b{:08b}",crc, b'a' as u32)
}