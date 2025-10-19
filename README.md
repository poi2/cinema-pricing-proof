# 🎬 映画館料金計算システム（Creusot 形式検証版）

映画館のチケット料金計算ロジックを Rust + Creusot で実装し、価格計算の正当性を形式的に検証するプロジェクトです。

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

### ビジネスルール
- 割引は1種類のみ適用（併用不可）
- カップル割が最優先で適用される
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
│   └── tests.rs           # ユニットテスト（13ケース）
└── proofs/
    └── price_proof.rs     # Creusot証明コード
```

## 🧪 テストケース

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

## 🔧 開発環境

- **Rust**: 2021 edition
- **Creusot**: 0.6+
- **依存関係**: `creusot-contracts`

## 📊 使用例

```rust
use price::{TicketInput, Gender, Format, compute_price};

// 大人男性、標準上映
let adult = TicketInput {
    age: 25,
    gender: Gender::Male,
    is_wednesday: false,
    couple: false,
    format: Format::Standard,
};
assert_eq!(compute_price(&adult), 1800);

// 女性、水曜日、3D上映（レディースデー適用）
let ladies_day = TicketInput {
    age: 30,
    gender: Gender::Female,
    is_wednesday: true,
    couple: false,
    format: Format::ThreeD,
};
assert_eq!(compute_price(&ladies_day), 1200 + 400); // 1600円
```

## ✅ 証明対象

Creusotによって以下の性質が形式的に証明されます：

1. **非負性**: `compute_price(input) >= 0`
2. **割引併用制限**: 複数割引の同時適用なし
3. **追加料金正確性**: 3D/4D料金の正しい計算
4. **年齢区分整合性**: 年齢とチケット種別の対応

## 🚧 注意事項

- Creusot属性は現在コメントアウトされています
- 形式検証を行う場合は、該当コメントを解除してください
- Creusotのインストールにはnightly Rustが必要な場合があります

## 📖 詳細情報

形式検証の意義と技術背景については [FORMAL_VERIFICATION.md](./FORMAL_VERIFICATION.md) をご覧ください。