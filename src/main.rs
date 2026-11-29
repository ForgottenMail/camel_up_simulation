use std::collections::HashMap;

struct DieRoll {
    camel: Camel,
    value: u32,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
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
    let mut board: u64 = 0;

    let rolls: Vec<DieRoll> = vec![
        DieRoll {
            camel: Camel::Green,
            value: 1,
        },
        DieRoll {
            camel: Camel::Green,
            value: 2,
        },
        DieRoll {
            camel: Camel::Green,
            value: 3,
        },
        DieRoll {
            camel: Camel::Yellow,
            value: 1,
        },
        DieRoll {
            camel: Camel::Yellow,
            value: 2,
        },
        DieRoll {
            camel: Camel::Yellow,
            value: 3,
        },
        DieRoll {
            camel: Camel::Red,
            value: 1,
        },
        DieRoll {
            camel: Camel::Red,
            value: 2,
        },
        DieRoll {
            camel: Camel::Red,
            value: 3,
        },
        DieRoll {
            camel: Camel::Blue,
            value: 1,
        },
        DieRoll {
            camel: Camel::Blue,
            value: 2,
        },
        DieRoll {
            camel: Camel::Blue,
            value: 3,
        },
        DieRoll {
            camel: Camel::Purple,
            value: 1,
        },
        DieRoll {
            camel: Camel::Purple,
            value: 2,
        },
        DieRoll {
            camel: Camel::Purple,
            value: 3,
        },
        DieRoll {
            camel: Camel::Black,
            value: 1,
        },
        DieRoll {
            camel: Camel::Black,
            value: 2,
        },
        DieRoll {
            camel: Camel::Black,
            value: 3,
        },
        DieRoll {
            camel: Camel::White,
            value: 1,
        },
        DieRoll {
            camel: Camel::White,
            value: 2,
        },
        DieRoll {
            camel: Camel::White,
            value: 3,
        },
    ];

    println!(
        "Results: {:#?}",
        simulate_leg(board, rolls, None, None, None)
    );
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

fn read_camel(board: u64, camel: Camel) -> (u64, u64) {
    let position = read_bits(board, camel.clone() as u32, 5);
    let height = read_bits(board, camel.clone() as u32 + 5, 3);

    (position, height)
}

fn write_camel(mut board: u64, camel: Camel, pos: &u64, height: &u64) -> u64 {
    board = write_bits(board, camel.clone() as u32, 5, pos);
    board = write_bits(board, camel.clone() as u32 + 5, 3, height);

    println!("Raw bits of board, {:0b}", board);

    board
}

fn move_camel(board: u64, roll: DieRoll) -> u64 {
    let color = roll.camel.clone();
    let (pos, _) = read_camel(board, color.clone());

    let colors = vec![
        Camel::Green,
        Camel::Yellow,
        Camel::Red,
        Camel::Blue,
        Camel::Purple,
        Camel::Black,
        Camel::White,
    ];

    let mut position: u64;
    let mut height: u64 = 0;

    for camel in colors {
        (position, _) = read_camel(board, camel);

        if pos == position {
            height += 1;
        }
    }

    write_camel(board, color, &pos, &height)
}

fn first_cammel(board: u64) -> Camel {
    let colors = vec![
        Camel::Green,
        Camel::Yellow,
        Camel::Red,
        Camel::Blue,
        Camel::Purple,
        Camel::Black,
        Camel::White,
    ];

    let mut pos;
    let mut height;

    let mut record_camel = Camel::Green;
    let mut record_pos = 0;
    let mut record_height = 0;

    for camel in colors {
        (pos, height) = read_camel(board, camel.clone());

        if pos >= record_pos && height > record_height {
            record_camel = camel;
            record_pos = pos;
            record_height = height;
        }
    }

    record_camel
}

fn simulate_leg(
    mut board: u64,
    mut rolls: Vec<DieRoll>,
    retain: Option<Camel>,
    roll: Option<DieRoll>,
    mut probabilities: Option<HashMap<Camel, u32>>,
) -> HashMap<Camel, u32> {
    match roll {
        Some(roll) => {
            board = move_camel(board, roll);
        }
        None => (),
    }

    match retain {
        Some(retain) => {
            rolls.retain(|roll| roll.camel != retain);
        }
        None => (),
    }

    if rolls.len() <= 3 {
        let winner = first_cammel(board);

        let probabilities = probabilities.get_or_insert_with(HashMap::new);
        *probabilities.entry(winner).or_insert(0) += 1;
    } else {
        for roll in rolls {
            let retain = roll.camel.clone();

            probabilities = Some(simulate_leg(
                board,
                Vec::new(),
                Some(retain),
                Some(roll),
                probabilities,
            ));
        }
    }

    probabilities.unwrap_or_default()
}
