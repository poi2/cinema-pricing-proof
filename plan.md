# 🎯 映画館料金計算 Creusot 形式検証プロジェクト - 実装計画

## 📋 タスクリスト

### Phase 1: プロジェクト基盤構築
1. **Cargoプロジェクトを生成** (`cargo new movie_price_proof --bin`)
2. **Cargo.tomlにCreusot関連の設定を追加**
3. **creusot.toml設定ファイルを作成**

### Phase 2: 型システム設計
4. **型定義を作成** (TicketInput構造体、Gender、Format列挙型など)

### Phase 3: コア実装
5. **price.rsに価格計算ロジック** (compute_price関数) を実装
6. **spec.rsに仕様・前提条件・不変条件を定義**

### Phase 4: 形式検証
7. **Creusot仕様を付与** (#[requires], #[ensures], #[predicate])
8. **proofs/price_proof.rsに証明コードを追加**

### Phase 5: テスト&検証
9. **tests.rsにユニットテストを作成**
10. **cargo creusotで検証実行とエラー修正**
11. **cargo testでユニットテスト実行と確認**

## 🎯 証明対象の性質

```rust
// 形式的に証明したい性質
requires(valid_input(i))
ensures(result >= 0)
ensures(!multiple_discounts(i))
ensures(correct_additional_charge(i, result))
```

### 具体的な証明項目
- **非負性保証**: `compute_price(i)` は負の値を返さない
- **割引併用制限**: 複数割引を同時適用しない仕様を満たす
- **追加料金正確性**: 3D/4D 追加料金が正しく計算される
- **整合性**: 年齢とチケット種別の対応が正しい

## 🏗️ プロジェクト構成

```text
movie_price_proof/
├─ Cargo.toml              // Creusot依存関係設定
├─ creusot.toml            // Creusot設定
├─ src/
│  ├─ main.rs              // エントリポイント（空または例示的）
│  ├─ price.rs             // 価格計算ロジック
│  ├─ spec.rs              // 仕様・前提条件・不変条件
│  └─ tests.rs             // ユニットテスト
└─ proofs/
   └─ price_proof.rs       // Creusot による証明コード
```

## 📜 ビジネス仕様

| 項目 | 詳細 |
|------|------|
| **基本料金** | 大人1800円、大学生1500円、高校生1200円、小人1000円 |
| **シルバー割** | 60歳以上は1100円 |
| **レディースデー割引** | 女性で水曜日なら1200円 |
| **カップル割** | 男女ペアで2人分2400円 |
| **3D/4D追加料金** | +400円 / +1000円 |
| **併用制限** | 割引は1種のみ適用可 |
| **不変条件** | 結果は常に `>= 0` かつ整数 |

## 🚀 実行方法

```bash
# 依存ライブラリインストール
cargo install creusot

# 形式検証実行
cargo creusot

# ユニットテスト実行
cargo test
```

## ✅ 期待される成果物

- `compute_price` 関数がCreusotで証明済み
- 主要なビジネスロジック（割引、追加料金、併用制限）が形式的に保証
- Rustのユニットテストでも実行確認可能