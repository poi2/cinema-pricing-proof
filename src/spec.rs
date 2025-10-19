// use creusot_contracts::*;
use crate::price::{TicketInput, Gender, Format};

// #[predicate]
pub fn valid_input(input: TicketInput) -> bool {
    input.valid()
}

// #[predicate]
pub fn non_negative_price(price: u32) -> bool {
    price >= 0
}

// #[predicate] 
pub fn no_multiple_discounts(input: TicketInput) -> bool {
    let discount_count = 
        (if input.couple { 1 } else { 0 }) +
        (if input.is_senior() { 1 } else { 0 }) +
        (if input.gender == Gender::Female && input.is_wednesday { 1 } else { 0 });
    discount_count <= 1
}

// #[predicate]
pub fn correct_format_charge(input: TicketInput, base_price: u32, final_price: u32) -> bool {
    match input.format {
        Format::Standard => final_price == base_price,
        Format::ThreeD => final_price == base_price + 400,
        Format::FourD => final_price == base_price + 1000,
    }
}

// #[predicate]
pub fn price_range_valid(price: u32) -> bool {
    price >= 1100 && price <= 3400  // 最小シルバー割から最大4D料金まで
}

// #[predicate]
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