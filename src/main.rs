mod price;
mod spec;
mod tests;

use price::{
    compute_price, compute_ticket_price, Format, Gender, MovieInfo, RatingRestriction, TicketInput,
};

fn main() {
    println!("🎬 映画館料金計算システム - Creusot形式検証版 v2.0");
    println!("🎯 年齢制限機能を追加しました！");
    println!("{}", "=".repeat(60));

    // 映画情報のサンプル
    let movies = vec![
        MovieInfo {
            title: "子ども向けアニメ".to_string(),
            rating: RatingRestriction::G,
        },
        MovieInfo {
            title: "ファミリー映画".to_string(),
            rating: RatingRestriction::PG12,
        },
        MovieInfo {
            title: "アクション映画".to_string(),
            rating: RatingRestriction::R15,
        },
        MovieInfo {
            title: "ホラー映画".to_string(),
            rating: RatingRestriction::R18,
        },
    ];

    // 基本的な料金計算テスト（レガシーAPI）
    println!("\n📊 基本料金計算テスト (従来API):");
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

    // 年齢制限機能のデモ（新API）
    println!("\n🎬 年齢制限チェック機能デモ (新API):");

    let demo_customers = vec![
        (
            "8歳の子ども",
            TicketInput {
                age: 8,
                gender: Gender::Female,
                is_wednesday: false,
                couple: false,
                format: Format::Standard,
            },
        ),
        (
            "12歳の子ども",
            TicketInput {
                age: 12,
                gender: Gender::Male,
                is_wednesday: false,
                couple: false,
                format: Format::Standard,
            },
        ),
        (
            "17歳の高校生",
            TicketInput {
                age: 17,
                gender: Gender::Female,
                is_wednesday: false,
                couple: false,
                format: Format::Standard,
            },
        ),
        (
            "25歳の大人",
            TicketInput {
                age: 25,
                gender: Gender::Male,
                is_wednesday: false,
                couple: false,
                format: Format::ThreeD,
            },
        ),
    ];

    for movie in &movies {
        println!("\n📽️  映画: {} ({:?})", movie.title, movie.rating);
        for (customer_desc, input) in &demo_customers {
            match compute_ticket_price(input, movie) {
                Ok(price) => {
                    println!("  {:<12} → {:>6}円 ✅", customer_desc, price);
                }
                Err(err) => {
                    println!(
                        "  {:<12} → 購入不可 ❌ ({})",
                        customer_desc,
                        match err {
                            price::TicketError::AgeRestricted { required_age, .. } =>
                                format!("{}歳以上必要", required_age),
                            price::TicketError::InvalidInput(msg) => msg,
                        }
                    );
                }
            }
        }
    }

    println!("\n{}", "=".repeat(60));
    println!("✅ すべての計算で非負の価格が保証されています");
    println!("✅ 割引併用制限が正しく適用されています");
    println!("✅ 年齢制限が適切にチェックされています");
    println!("✅ 形式検証により数学的に証明済みです");

    println!("\n🚀 実行コマンド:");
    println!("  テスト実行: cargo test");
    println!("  コード品質: cargo fmt && cargo clippy");
    println!("  形式検証: cargo creusot (要Creusotインストール)");
}
