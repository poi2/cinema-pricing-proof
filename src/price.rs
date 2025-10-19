// use creusot_contracts::*;
// 
// 注意: Creusot形式検証を実行する場合は、上記をアンコメントし、
// 以下の仕様属性も有効化してください。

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RatingRestriction {
    G,    // 全年齢対象
    PG12, // 12歳未満は保護者同伴が望ましい
    R15,  // 15歳未満鑑賞禁止
    R18,  // 18歳未満鑑賞禁止
}

#[derive(Debug, Clone)]
pub struct MovieInfo {
    pub title: String,
    pub rating: RatingRestriction,
}

#[derive(Debug, PartialEq)]
pub enum TicketError {
    AgeRestricted {
        required_age: u8,
        customer_age: u8,
        movie_title: String,
    },
    InvalidInput(String),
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
    #[allow(dead_code)]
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
    #[allow(dead_code)]
    pub fn is_adult(self) -> bool {
        self.age >= 18
    }

    // #[predicate]
    pub fn is_senior(self) -> bool {
        self.age >= 60
    }
}

// #[ensures(result >= 0)]  // Creusot: 非負性保証
pub fn compute_price(input: &TicketInput) -> u32 {
    let base_price = get_base_price(input);
    let discounted_price = apply_discount(input, base_price);
    add_format_charge(input, discounted_price)
}

// #[requires(input.valid())]
// #[ensures(result >= 1000 && result <= 1800)]
fn get_base_price(input: &TicketInput) -> u32 {
    if input.is_child() {
        1000 // 小人
    } else if input.is_high_school() {
        1200 // 高校生
    } else if input.is_university() {
        1500 // 大学生
    } else {
        1800 // 大人
    }
}

// #[requires(input.valid())]
// #[requires(base_price >= 1000 && base_price <= 1800)]
// #[ensures(result >= 1100 && result <= 2400)]
fn apply_discount(input: &TicketInput, base_price: u32) -> u32 {
    if input.couple {
        2400 // カップル割
    } else if input.is_senior() {
        1100 // シルバー割
    } else if input.gender == Gender::Female && input.is_wednesday {
        1200 // レディースデー割引
    } else {
        base_price // 割引なし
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

// 年齢制限チェック関数（軸分離）
// #[requires(input.valid())]
#[allow(dead_code)]
fn check_age_restriction(input: &TicketInput, movie: &MovieInfo) -> Result<(), TicketError> {
    let required_age = match movie.rating {
        RatingRestriction::G => 0,
        RatingRestriction::PG12 => 12,
        RatingRestriction::R15 => 15,
        RatingRestriction::R18 => 18,
    };

    if input.age < required_age {
        Err(TicketError::AgeRestricted {
            required_age,
            customer_age: input.age,
            movie_title: movie.title.clone(),
        })
    } else {
        Ok(())
    }
}

// 入力値検証関数（軸分離）
// #[requires(true)]
#[allow(dead_code)]
fn validate_input(input: &TicketInput) -> Result<(), TicketError> {
    if input.age > 120 {
        return Err(TicketError::InvalidInput(
            "年齢が範囲外です (0-120歳)".to_string(),
        ));
    }
    Ok(())
}

// 統合されたチケット価格計算関数
// #[requires(true)]
// #[ensures(result.is_ok() ==> result.unwrap() >= 0)]
pub fn compute_ticket_price(input: &TicketInput, movie: &MovieInfo) -> Result<u32, TicketError> {
    // 1. 入力値検証
    validate_input(input)?;

    // 2. 年齢制限チェック
    check_age_restriction(input, movie)?;

    // 3. 価格計算（既存ロジック）
    let price = compute_price(input);

    Ok(price)
}
