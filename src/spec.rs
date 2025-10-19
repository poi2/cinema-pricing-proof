// use creusot_contracts::*;
use crate::price::{Format, Gender, TicketInput};

// #[predicate]
#[allow(dead_code)]
pub fn valid_input(input: TicketInput) -> bool {
    input.valid()
}

// #[predicate]
#[allow(dead_code, clippy::absurd_extreme_comparisons)]
pub fn non_negative_price(_price: u32) -> bool {
    // u32は常に非負なので、この関数は常にtrueを返す
    // Creusot用の形式仕様として保持
    true
}

// #[predicate]
#[allow(dead_code)]
pub fn no_multiple_discounts(input: TicketInput) -> bool {
    let discount_count = (if input.couple { 1 } else { 0 })
        + (if input.is_senior() { 1 } else { 0 })
        + (if input.gender == Gender::Female && input.is_wednesday {
            1
        } else {
            0
        });
    discount_count <= 1
}

// #[predicate]
#[allow(dead_code)]
pub fn correct_format_charge(input: TicketInput, base_price: u32, final_price: u32) -> bool {
    match input.format {
        Format::Standard => final_price == base_price,
        Format::ThreeD => final_price == base_price + 400,
        Format::FourD => final_price == base_price + 1000,
    }
}

// #[predicate]
#[allow(dead_code)]
pub fn price_range_valid(price: u32) -> bool {
    (1100..=3400).contains(&price) // 最小シルバー割から最大4D料金まで
}

// #[predicate]
#[allow(dead_code)]
pub fn discount_logic_correct(input: TicketInput, base_price: u32, discounted_price: u32) -> bool {
    if input.couple {
        discounted_price == 2400
    } else if input.is_senior() {
        discounted_price == 1100
    } else if input.gender == Gender::Female && input.is_wednesday {
        discounted_price == 1200
    } else {
        discounted_price == base_price
    }
}
