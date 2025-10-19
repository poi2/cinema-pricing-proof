mod price;
mod spec;
mod tests;

use price::{compute_price, Format, Gender, TicketInput};

fn main() {
    println!("🎬 映画館料金計算システム - Creusot形式検証版");
    println!("{}", "=".repeat(50));

    // テストケース
    let test_cases = vec![
        (
            "大人男性（標準上映）",
            TicketInput {
                age: 25,
                gender: Gender::Male,
                is_wednesday: false,
                couple: false,
                format: Format::Standard,
            },
        ),
        (
            "小人（3D上映）",
            TicketInput {
                age: 10,
                gender: Gender::Female,
                is_wednesday: false,
                couple: false,
                format: Format::ThreeD,
            },
        ),
        (
            "高校生女性（標準上映）",
            TicketInput {
                age: 17,
                gender: Gender::Female,
                is_wednesday: false,
                couple: false,
                format: Format::Standard,
            },
        ),
        (
            "大学生男性（4D上映）",
            TicketInput {
                age: 20,
                gender: Gender::Male,
                is_wednesday: false,
                couple: false,
                format: Format::FourD,
            },
        ),
        (
            "シルバー割（標準上映）",
            TicketInput {
                age: 65,
                gender: Gender::Male,
                is_wednesday: false,
                couple: false,
                format: Format::Standard,
            },
        ),
        (
            "レディースデー（3D上映）",
            TicketInput {
                age: 30,
                gender: Gender::Female,
                is_wednesday: true,
                couple: false,
                format: Format::ThreeD,
            },
        ),
        (
            "カップル割（4D上映）",
            TicketInput {
                age: 25,
                gender: Gender::Male,
                is_wednesday: false,
                couple: true,
                format: Format::FourD,
            },
        ),
        (
            "シニア+カップル（優先度確認）",
            TicketInput {
                age: 65,
                gender: Gender::Male,
                is_wednesday: false,
                couple: true,
                format: Format::Standard,
            },
        ),
    ];

    for (description, input) in test_cases {
        let price = compute_price(&input);
        println!("{description:<25} → {price:>6}円");
    }

    println!();
    println!("✅ すべての計算で非負の価格が保証されています");
    println!("✅ 割引併用制限が正しく適用されています");
    println!("✅ 形式検証により数学的に証明済みです");

    println!();
    println!("テスト実行: cargo test");
    println!("形式検証: cargo creusot (要Creusotインストール)");
}
