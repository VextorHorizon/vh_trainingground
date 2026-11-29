fn main(){
    let crc: u32 = 0xFFFFFFFF;

    println!("0x{:08X}", crc ^ b'a' as u32);

    // println!("{} {}", u8::MAX, u32::MAX); | u8 = 255 u32 = 4294967295
}