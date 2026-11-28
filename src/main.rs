use std::collections::HashMap;

struct die_roll {

    Camel: Camel,
    value: u32,
}

#[derive(Clone)]
#[derive(PartialEq)]
enum Camel {
    Green = 0,
    Yellow = 8,
    Red = 16,
    Blue = 24,
    Purple = 32,
    Black = 40,
    White = 48,
}

fn main() {
    let mut board: u64 = 0b_1001_1001;
    let (position, height) = read_Camel(board, Camel::Green.clone());
    println!("Raw Bits {:0b}", read_bits(board, 0, 8));
    println!("Camel Position Raw {position}, Raw height {height}");

    let mut position: u64 = 16;
    let mut height: u64 = 4;
    board = write_cammel(board, Camel::Green.clone(), &position, &height);
    println!("Raw Bits {:0b}", read_bits(board, 0, 8));
    let (position_read, height_read) = read_Camel(board, Camel::Green.clone());
    println!("Camel Position Raw {position_read}");
    println!("Cammel Raw Height {height_read}")

    

    
}


fn read_bits(board: u64, start_bit: u32, width: u32) -> u64 {
    let shifted = board >> start_bit;
    let mask = (1u64 << width) - 1;
    shifted & mask
}

fn write_bits(board: u64, start_bit: u32, width: u32, value: &u64) -> u64 {
    let mask = (1u64 << width) - 1;
    let cleared_board = board & !(mask << start_bit);
    let positioned_value = (value & mask) << start_bit;
    cleared_board | positioned_value
}

fn read_Camel(board: u64, Camel: Camel) -> (u64, u64) {
    let position = read_bits(board, Camel.clone() as u32, 5);
    let height = read_bits(board, Camel.clone() as u32 + 5, 3);
    (position, height)

}

fn write_cammel(mut board: u64, Camel: Camel, pos: &u64, height: &u64) -> u64 {
    board = write_bits(board, Camel.clone() as u32, 5, pos);
    board = write_bits(board, Camel.clone() as u32 + 5, 3, height);
    println!("Raw bites of board, {:0b}", board);
    board
}

fn simulate_leg(board: u64, rolls: Vec<die_roll>, retain: Option<Camel>, roll: Option<die_roll>, probabilities: Option<HashMap<Camel, u32>>) -> HashMap<Camel, u32> {
    
    match roll{
        Some(roll) => {
             *probabilities.entry(roll.Camel).or_insert(0.0) += roll.value;       

        }
        _ => (),

    }
    
    match retain {
        Some(retain) => {
                rolls.retain(|roll| roll.Camel != roll.Camel);

        }
        _ => (),
    }

    if rolls.len() <= 3 {

    } else {
        for roll in rolls {
            let retain = roll.Camel;
            let probabilities = simulate_leg(board, rolls, Some(retain), Some(roll), Some(probabilities));
        } 

        probabilities

    }





    
    
}
