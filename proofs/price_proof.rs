use creusot_contracts::*;
use crate::price::{TicketInput, Gender, Format, compute_price, get_base_price, apply_discount, add_format_charge};
use crate::spec::*;

#[proof]
fn prove_price_non_negative() {
    let input = TicketInput {
        age: 25,
        gender: Gender::Male,
        is_wednesday: false,
        couple: false,
        format: Format::Standard,
    };
    
    proof_assert!(input.valid());
    let price = compute_price(&input);
    proof_assert!(price >= 0);
}

#[proof] 
fn prove_base_price_bounds() {
    let input_child = TicketInput {
        age: 10,
        gender: Gender::Male,
        is_wednesday: false,
        couple: false,
        format: Format::Standard,
    };
    
    let input_adult = TicketInput {
        age: 30,
        gender: Gender::Male,
        is_wednesday: false,
        couple: false,
        format: Format::Standard,
    };
    
    proof_assert!(input_child.valid());
    proof_assert!(input_adult.valid());
    
    let child_base = get_base_price(&input_child);
    let adult_base = get_base_price(&input_adult);
    
    proof_assert!(child_base >= 1000 && child_base <= 1800);
    proof_assert!(adult_base >= 1000 && adult_base <= 1800);
}

#[proof]
fn prove_discount_consistency() {
    let couple_input = TicketInput {
        age: 25,
        gender: Gender::Male,
        is_wednesday: false,
        couple: true,
        format: Format::Standard,
    };
    
    let senior_input = TicketInput {
        age: 65,
        gender: Gender::Male,
        is_wednesday: false,
        couple: false,
        format: Format::Standard,
    };
    
    proof_assert!(couple_input.valid());
    proof_assert!(senior_input.valid());
    
    let base_price = 1800;
    let couple_discount = apply_discount(&couple_input, base_price);
    let senior_discount = apply_discount(&senior_input, base_price);
    
    proof_assert!(couple_discount == 2400);
    proof_assert!(senior_discount == 1100);
}

#[proof]
fn prove_format_charge_correctness() {
    let input_3d = TicketInput {
        age: 25,
        gender: Gender::Male,
        is_wednesday: false,
        couple: false,
        format: Format::ThreeD,
    };
    
    let input_4d = TicketInput {
        age: 25,
        gender: Gender::Male,
        is_wednesday: false,
        couple: false,
        format: Format::FourD,
    };
    
    proof_assert!(input_3d.valid());
    proof_assert!(input_4d.valid());
    
    let base_price = 1800;
    let price_3d = add_format_charge(&input_3d, base_price);
    let price_4d = add_format_charge(&input_4d, base_price);
    
    proof_assert!(price_3d == base_price + 400);
    proof_assert!(price_4d == base_price + 1000);
}

#[proof]
fn prove_ladies_day_discount() {
    let ladies_day_input = TicketInput {
        age: 25,
        gender: Gender::Female,
        is_wednesday: true,
        couple: false,
        format: Format::Standard,
    };
    
    proof_assert!(ladies_day_input.valid());
    
    let base_price = 1800;
    let discounted_price = apply_discount(&ladies_day_input, base_price);
    
    proof_assert!(discounted_price == 1200);
}

#[proof]
fn prove_no_multiple_discounts() {
    let senior_couple_input = TicketInput {
        age: 65,
        gender: Gender::Male,
        is_wednesday: false,
        couple: true,
        format: Format::Standard,
    };
    
    proof_assert!(senior_couple_input.valid());
    
    let base_price = 1800;
    let discounted_price = apply_discount(&senior_couple_input, base_price);
    
    // カップル割が優先される（最初にチェックされる）
    proof_assert!(discounted_price == 2400);
}