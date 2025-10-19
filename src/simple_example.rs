// 最初のCreusot体験用のシンプルな例

use creusot_contracts::*;

#[ensures(result >= 0)]
pub fn simple_add(a: u32, b: u32) -> u32 {
    a + b
}

#[requires(x > 0)]
#[ensures(result == x * 2)]
pub fn double(x: u32) -> u32 {
    x + x
}

// より複雑な例
#[requires(age <= 120)]
#[ensures(result >= 1000 && result <= 1800)]
pub fn simple_price(age: u8) -> u32 {
    if age < 15 {
        1000  // 小人
    } else if age >= 60 {
        1100  // シルバー割
    } else {
        1800  // 大人
    }
}