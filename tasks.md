# 🎯 Creusot 形式検証プロジェクト計画書

## 概要

映画館の料金計算ロジックを Rust + Creusot を用いて形式的に検証する。
証明対象は **価格計算関数 (`compute_price`)** の正当性のみとする。
テスト実行はユニットテストで行い、Webサーバ実装などは含まない。

---

## 🧩 目的

* 入力条件（年齢・性別・座席・割引・上映形式など）に対して、**常に非負の価格を返す**ことを保証。
* 同時に、**割引の併用ルール**など、ビジネスロジック上の不変条件も形式的に証明。
* Rust コードとしてそのままビルド・テスト可能であること。

---

## 🧱 プロジェクト構成

```text
movie_price_proof/
├─ Cargo.toml
├─ creusot.toml
├─ src/
│  ├─ main.rs               // 空または例示的
│  ├─ price.rs              // 価格計算ロジック
│  ├─ spec.rs               // 仕様・前提条件・不変条件
│  └─ tests.rs              // ユニットテスト
└─ proofs/
   └─ price_proof.rs        // Creusot による証明コード
```

---

## 📜 仕様（仕様書ベース）

| 項目            | 説明                                    |
| ------------- | ------------------------------------- |
| **基本料金**      | 大人 1800円、大学生 1500円、高校生 1200円、小人 1000円 |
| **シルバー割**     | 60歳以上は 1100円                          |
| **レディースデー割引** | 女性で水曜日なら 1200円                        |
| **カップル割**     | 男女ペアで2人分 2400円                        |
| **3D/4D追加料金** | +400円 / +1000円                        |
| **併用制限**      | 割引は1種のみ適用可                            |
| **不変条件**      | 結果は常に `>= 0` かつ整数                     |

---

## 🧠 Creusot で証明したい性質

```rust
// informally
requires(valid_input(i))
ensures(result >= 0)
ensures(!multiple_discounts(i))
ensures(correct_additional_charge(i, result))
```

具体的には：

1. `compute_price(i)` は **負の値を返さない**
2. **複数割引**を同時適用しない仕様を満たす
3. 3D/4D 追加料金が正しく計算される
4. 年齢とチケット種別の対応が正しい

---

## 🦀 コーディング方針

* `price.rs` に純粋関数スタイルで `compute_price(input: &TicketInput) -> u32` を定義。
* `spec.rs` に Creusot の契約属性（`#[requires]`, `#[ensures]`）を記述。
* `proofs/price_proof.rs` にて、Creusot の `proof` 関数で証明構造を記述。
* 証明を通したコードを `cargo creusot` で検証。
* `tests.rs` で通常のRustユニットテストを実行（実際の価格出力確認）。

---

## 🧪 実行方法

```bash
# 依存ライブラリ
cargo install creusot

# 検証実行
cargo creusot

# テスト実行
cargo test
```

---

## 🧭 実装ステップ（Claude Code 用タスク）

1. **Cargo プロジェクトを生成**

   * `cargo new movie_price_proof --bin`
   * `Cargo.toml` に Creusot 関連の設定を追加。

2. **型定義を作成**

   ```rust
   pub struct TicketInput {
       pub age: u8,
       pub gender: Gender,
       pub is_wednesday: bool,
       pub couple: bool,
       pub format: Format,
   }
   ```

3. **ビジネスロジックを `price.rs` に実装**

4. **Creusot 仕様を付与**

   * `#[requires(...)]`
   * `#[ensures(...)]`
   * `#[predicate]` などを利用して仕様を formalize。

5. **証明コードを追加**

   * `proofs/price_proof.rs` に補助定理を作成。
   * 「結果が0以上」「割引が一貫して1種類のみ」などを証明。

6. **ユニットテスト**

   * `tests.rs` に `assert_eq!()` ベースのテストを追加。
   * 実際の入力例で正しい値を返すことを確認。

---

## ✅ 成果物

* `compute_price` 関数が **Creusot で証明済み**。
* 主要なビジネスロジック（割引、追加料金、併用制限）が **形式的に保証**。
* Rust のユニットテストでも **実行確認可能**。

---

## 🚀 拡張構想（任意）

* 年齢や割引を設定ファイルからロードするように拡張。
* Creusot 証明を CI（GitHub Actions）で自動実行。
* 価格ロジック部分を Wasm 化して他言語から呼び出す。

---

もし希望があれば、
このプランに対応する **Claude Code へのプロンプト例**（＝具体的な依頼文）も書けます。
出しますか？
