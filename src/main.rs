fn main() {
    let mut board: u64 = 0b1000_0000_0001;
    println!("Board Raw Bits: {:0b}", board);

    board = write_bits(board, 0, 12, 2048_u64);
    println!("Board Raw Bits: {:0b}", board);
    
}


fn read_bits(board: u64, start_bit: u32, width: u32) -> u64 {
    let shifted = board >> start_bit;
    let mask = (1u64 << width) - 1;
    shifted & mask
}

fn write_bits(board: u64, start_bit: u32, width: u32, value: u64) -> u64 {
    let mask = (1u64 << width) - 1;
    let cleared_board = board & !(mask << start_bit);
    let positioned_value = (value & mask) << start_bit;
    cleared_board | positioned_value
}



