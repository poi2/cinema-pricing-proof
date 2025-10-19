// use creusot_contracts::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gender {
    Male,
    Female,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Format {
    Standard,
    ThreeD,
    FourD,
}

#[derive(Debug, Clone, Copy)]
pub struct TicketInput {
    pub age: u8,
    pub gender: Gender,
    pub is_wednesday: bool,
    pub couple: bool,
    pub format: Format,
}

impl TicketInput {
    // #[predicate]
    pub fn valid(self) -> bool {
        self.age <= 120
    }
    
    // #[predicate]
    pub fn is_child(self) -> bool {
        self.age < 15
    }
    
    // #[predicate]
    pub fn is_high_school(self) -> bool {
        self.age >= 15 && self.age <= 18
    }
    
    // #[predicate]
    pub fn is_university(self) -> bool {
        self.age > 18 && self.age <= 22
    }
    
    // #[predicate]
    pub fn is_adult(self) -> bool {
        self.age >= 18
    }
    
    // #[predicate]
    pub fn is_senior(self) -> bool {
        self.age >= 60
    }
}

// #[requires(input.valid())]
// #[ensures(result >= 0)]
pub fn compute_price(input: &TicketInput) -> u32 {
    let base_price = get_base_price(input);
    let discounted_price = apply_discount(input, base_price);
    let final_price = add_format_charge(input, discounted_price);
    
    final_price
}

// #[requires(input.valid())]
// #[ensures(result >= 1000 && result <= 1800)]
fn get_base_price(input: &TicketInput) -> u32 {
    if input.is_child() {
        1000  // 小人
    } else if input.is_high_school() {
        1200  // 高校生
    } else if input.is_university() {
        1500  // 大学生
    } else {
        1800  // 大人
    }
}

// #[requires(input.valid())]
// #[requires(base_price >= 1000 && base_price <= 1800)]
// #[ensures(result >= 1100 && result <= 2400)]
fn apply_discount(input: &TicketInput, base_price: u32) -> u32 {
    if input.couple {
        2400  // カップル割
    } else if input.is_senior() {
        1100  // シルバー割
    } else if input.gender == Gender::Female && input.is_wednesday {
        1200  // レディースデー割引
    } else {
        base_price  // 割引なし
    }
}

// #[requires(input.valid())]
// #[requires(base_price >= 1100 && base_price <= 2400)]
// #[ensures(result >= 1100)]
fn add_format_charge(input: &TicketInput, base_price: u32) -> u32 {
    match input.format {
        Format::Standard => base_price,
        Format::ThreeD => base_price + 400,
        Format::FourD => base_price + 1000,
    }
}