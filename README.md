# 🎬 映画館料金計算システム（Creusot 形式検証版 v2.0）

映画館のチケット料金計算ロジックを Rust + Creusot で実装し、価格計算の正当性を形式的に検証するプロジェクトです。

## 🆕 v2.0 新機能
- **年齢制限チェック**: R指定映画の年齢制限を自動チェック
- **Result型API**: 安全なエラーハンドリングでチケット販売可否を判定
- **関数軸分離設計**: 検証・制限チェック・価格計算を独立した関数で実装

## 📋 機能概要

### 基本料金体系
- **大人**: 1,800円
- **大学生**: 1,500円（19-22歳）
- **高校生**: 1,200円（15-18歳）
- **小人**: 1,000円（15歳未満）

### 割引システム
- **シルバー割**: 60歳以上 → 1,100円
- **レディースデー**: 女性 + 水曜日 → 1,200円
- **カップル割**: 男女ペア → 2,400円（2人分）

### 追加料金
- **3D上映**: +400円
- **4D上映**: +1,000円

### 年齢制限システム
- **G**: 全年齢対象
- **PG12**: 12歳未満鑑賞注意
- **R15**: 15歳未満鑑賞禁止
- **R18**: 18歳未満鑑賞禁止

### ビジネスルール
- 割引は1種類のみ適用（併用不可）
- カップル割が最優先で適用される
- 年齢制限により販売不可の場合はエラーを返す
- 結果は常に非負の整数

## 🚀 実行方法

### 1. 通常のRustプログラムとして実行

```bash
# プロジェクトディレクトリに移動
cd movie_price_proof

# ビルド
cargo build

# 実行（サンプル価格計算）
cargo run

# ユニットテスト実行
cargo test
```

### 2. Creusot形式検証（要Creusotインストール）

```bash
# Creusotインストール（初回のみ）
cargo install creusot-contracts

# 形式検証用にCreusot属性を有効化
# src/price.rs と src/spec.rs のコメントアウトを解除
# （// use creusot_contracts::*; → use creusot_contracts::*;）
# （// #[requires(...)] → #[requires(...)]）

# 形式検証実行
cargo creusot
```

### 3. コード品質チェック

```bash
# コードフォーマット
cargo fmt

# Linting（警告チェック）
cargo clippy

# すべてを一括実行
cargo fmt && cargo clippy && cargo test
```

### 4. 個別テストケース

```bash
# 特定のテストのみ実行
cargo test test_adult_standard_price
cargo test test_senior_discount
cargo test test_couple_discount

# テスト詳細表示
cargo test -- --nocapture
```

## 📁 プロジェクト構成

```
movie_price_proof/
├── Cargo.toml              # Rust + Creusot依存関係
├── creusot.toml           # Creusot設定ファイル
├── README.md              # このファイル
├── FORMAL_VERIFICATION.md # 形式検証の意義と背景
├── src/
│   ├── main.rs            # メインエントリポイント
│   ├── price.rs           # 価格計算ロジック
│   ├── spec.rs            # 形式仕様定義
│   └── tests.rs           # ユニットテスト（20ケース）
└── proofs/
    └── price_proof.rs     # Creusot証明コード
```

## 🧪 テストケース

### 基本料金テスト
| テスト項目 | 説明 |
|------------|------|
| `test_adult_standard_price` | 大人標準料金（1,800円） |
| `test_child_price` | 小人料金（1,000円） |
| `test_high_school_price` | 高校生料金（1,200円） |
| `test_university_price` | 大学生料金（1,500円） |
| `test_senior_discount` | シルバー割（1,100円） |
| `test_ladies_day_discount` | レディースデー（1,200円） |
| `test_couple_discount` | カップル割（2,400円） |
| `test_3d_format_charge` | 3D追加料金（+400円） |
| `test_4d_format_charge` | 4D追加料金（+1,000円） |
| `test_senior_with_3d` | シルバー割+3D |
| `test_couple_with_4d` | カップル割+4D |
| `test_senior_couple_precedence` | 割引優先順位確認 |
| `test_all_prices_non_negative` | 全価格非負性確認 |

### 年齢制限テスト（v2.0新規）
| テスト項目 | 説明 |
|------------|------|
| `test_g_rated_movie_all_ages` | G指定映画の全年齢対応 |
| `test_r15_movie_allowed` | R15映画の適齢者許可 |
| `test_r15_movie_denied` | R15映画の年齢制限 |
| `test_r18_movie_denied` | R18映画の年齢制限 |
| `test_pg12_movie_boundary` | PG12の境界値テスト |
| `test_invalid_age_input` | 無効年齢の検証 |
| `test_r15_with_discount_and_format` | 制限付き映画の料金計算 |

## 🔧 開発環境

- **Rust**: 2021 edition
- **Creusot**: 0.6+
- **依存関係**: `creusot-contracts`

## 📊 使用例

### 基本的な料金計算（従来API）
```rust
use price::{TicketInput, Gender, Format, compute_price};

let adult = TicketInput {
    age: 25,
    gender: Gender::Male,
    is_wednesday: false,
    couple: false,
    format: Format::Standard,
};
assert_eq!(compute_price(&adult), 1800);
```

### 年齢制限チェック付き料金計算（新API v2.0）
```rust
use price::{TicketInput, Gender, Format, compute_ticket_price, 
            MovieInfo, RatingRestriction, TicketError};

let movie = MovieInfo {
    title: "アクション映画".to_string(),
    rating: RatingRestriction::R15,
};

let adult = TicketInput {
    age: 25,
    gender: Gender::Male,
    is_wednesday: false,
    couple: false,
    format: Format::ThreeD,
};

// 成功例
match compute_ticket_price(&adult, &movie) {
    Ok(price) => println!("価格: {}円", price), // 2200円
    Err(e) => println!("エラー: {:?}", e),
}

// 年齢制限で失敗する例
let child = TicketInput { age: 12, ..adult };
match compute_ticket_price(&child, &movie) {
    Ok(price) => println!("価格: {}円", price),
    Err(TicketError::AgeRestricted { required_age, customer_age, .. }) => {
        println!("年齢制限: {}歳以上必要（現在{}歳）", required_age, customer_age);
    }
    Err(e) => println!("その他のエラー: {:?}", e),
}
```

## ✅ 証明対象

Creusotによって以下の性質が形式的に証明されます：

### 基本料金計算
1. **非負性**: `compute_price(input) >= 0`
2. **割引併用制限**: 複数割引の同時適用なし
3. **追加料金正確性**: 3D/4D料金の正しい計算
4. **年齢区分整合性**: 年齢とチケット種別の対応

### 年齢制限チェック（v2.0新規）
5. **制限遵守**: `compute_ticket_price` は年齢制限を必ずチェック
6. **エラー安全性**: 制限違反時は適切なエラーを返す
7. **入力検証**: 無効な入力値を適切に検出
8. **関数分離**: 各検証関数が独立して正しく動作

## 🚧 注意事項

- Creusot属性は現在コメントアウトされています
- 形式検証を行う場合は、該当コメントを解除してください
- Creusotのインストールにはnightly Rustが必要な場合があります

## 📖 詳細情報

形式検証の意義と技術背景については [FORMAL_VERIFICATION.md](./FORMAL_VERIFICATION.md) をご覧ください。