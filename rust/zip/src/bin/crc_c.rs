fn main(){
    let mut crc: u32 = 0xFFFFFF9F; 
    let mut bit: u32 = crc & 1;
    crc = crc >> 1;

    if bit == 1{
        let result: u32 = crc ^ 0xEDB88320;
        println!("0x{:08X}",result)
    }
        //crc now = 0x7FFFFFCF
    bit = crc & 1;
    crc = crc >> 1;
    if bit == 1{
        let result: u32 = crc ^ 0xEDB88320;
        println!("0x{:08X}",result)
    }
}
