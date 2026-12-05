// C-x = :!cargo run
fn uc(i: u8) -> char {
    return char::from_u32(0x2650 + (i as u32)).unwrap_or('�');
}
const BK: u8 = 0x4;
const BQ: u8 = 0x5;
const BT: u8 = 0x6;
const BB: u8 = 0x7;
const BH: u8 = 0x8;
const BP: u8 = 0x9;
const WK: u8 = 0xA;
const WQ: u8 = 0xB;
const WT: u8 = 0xC;
const WB: u8 = 0xD;
const WH: u8 = 0xE;
const WP: u8 = 0xF;

fn main() {
    let board: [[u8; 8],8] = [BT, BH, BB, BK, BQ, BB, BH, BT];
    for piece in BK..=WH {
        println!("{}", uc(piece));
    }
    for piece in board {
        println!("{}", uc(piece));
    }
}
