# 🔬 形式検証の意義と Creusot を用いた映画料金システムの証明（v2.0対応）

## 📚 形式検証とは何か

**形式検証**（Formal Verification）は、数学的手法を用いてソフトウェアの正当性を厳密に証明する技術です。通常のテストが「特定の入力に対して期待通りの出力が得られる」ことを確認するのに対し、形式検証は「すべての可能な入力に対してプログラムが仕様通りに動作する」ことを数学的に保証します。

### 🎯 形式検証の価値

#### 1. **完全性の保証**
- テストは有限のケースしかカバーできないが、形式検証は**無限の入力空間**をカバー
- 「テストは誤りの存在を示すことはできるが、誤りの不在を示すことはできない」（E.W.ダイクストラ）という限界を克服

#### 2. **クリティカルシステムでの必須要件**
- 航空機制御システム、医療機器、金融取引システムなど
- バグが人命や巨額の損失に直結するシステムでは形式検証が標準

#### 3. **仕様の明確化**
- 形式的な仕様記述により、あいまいさを排除
- 開発者と利害関係者の間の共通理解を確立

## 🦀 なぜ Rust + Creusot なのか

### Rust の安全性基盤

Rustは既に以下の安全性を**コンパイル時**に保証します：

- **メモリ安全性**: バッファオーバーフロー、ダングリングポインタの防止
- **型安全性**: 型の不整合によるバグの防止
- **並行安全性**: データ競合の防止

### Creusot の役割

Creusotは、Rustの安全性をさらに**関数レベルの正当性**まで拡張します：

```rust
#[requires(input.valid())]           // 事前条件
#[ensures(result >= 0)]              // 事後条件
#[ensures(!multiple_discounts(input))] // ビジネスロジック保証
pub fn compute_price(input: &TicketInput) -> u32 {
    // 実装
}
```

### 他の形式検証ツールとの比較

| ツール | 言語 | 特徴 | 学習コストの高さ |
|--------|------|------|------------------|
| **Creusot** | Rust | 実用的、Rustエコシステム活用 | 中程度 |
| Dafny | 専用 | Microsoft開発、教育向け | 高い |
| SPARK | Ada | 航空宇宙産業標準 | 非常に高い |
| TLA+ | 専用 | 分散システム仕様記述 | 高い |
| Coq | 専用 | 定理証明支援系 | 非常に高い |

## 🎬 映画料金システムでの証明対象

### 1. **非負性の保証**

```rust
#[ensures(result >= 0)]
pub fn compute_price(input: &TicketInput) -> u32
```

**意義**: 料金計算で負の値が返されることは業務上あり得ない。この性質を数学的に保証することで、想定外の入力や計算エラーによる異常な結果を防ぐ。

### 2. **割引併用制限の証明**

```rust
#[predicate]
pub fn no_multiple_discounts(input: TicketInput) -> bool {
    let discount_count = 
        (if input.couple { 1 } else { 0 }) +
        (if input.is_senior() { 1 } else { 0 }) +
        (if input.gender == Gender::Female && input.is_wednesday { 1 } else { 0 });
    discount_count <= 1
}
```

**意義**: ビジネスルールの「割引は1種類のみ」を形式的に表現。価格戦略の整合性を保証し、想定外の割引併用による収益損失を防ぐ。

### 3. **価格範囲の妥当性**

```rust
#[ensures(result >= 1100 && result <= 3400)]
```

**意義**: 最小値（シルバー割1100円）から最大値（カップル割+4D: 2400+1000円）までの範囲を保証。異常な高額料金や低額料金の算出を防ぐ。

### 4. **年齢区分の整合性**

```rust
#[predicate]
pub fn valid_age_category(input: TicketInput) -> bool {
    // 年齢区分が重複しないことを保証
    !(input.is_child() && input.is_high_school()) &&
    !(input.is_high_school() && input.is_university())
}
```

**意義**: 年齢による料金区分が適切に分離されていることを保証。境界値での誤った分類を防ぐ。

### 5. **年齢制限チェックの完全性（v2.0新規）**

```rust
#[requires(true)]
#[ensures(result.is_ok() ==> check_age_restriction(input, movie).is_ok())]
pub fn compute_ticket_price(input: &TicketInput, movie: &MovieInfo) -> Result<u32, TicketError>
```

**意義**: 新しいResult型APIでは、チケット価格が正常に計算される場合、必ず年齢制限チェックが通過していることを保証。

### 6. **エラーハンドリングの正確性**

```rust
#[predicate]
pub fn age_restriction_error_correct(input: TicketInput, movie: MovieInfo, error: TicketError) -> bool {
    match error {
        TicketError::AgeRestricted { required_age, customer_age, .. } => {
            customer_age < required_age && 
            required_age == get_required_age(movie.rating)
        }
        _ => false
    }
}
```

**意義**: 年齢制限エラーが発生する場合、エラー情報が正確であることを保証。顧客年齢、必要年齢、映画タイトルが適切に設定される。

### 7. **関数軸分離の独立性**

```rust
#[ensures(validate_input(input).is_ok() ==> input.age <= 120)]
#[ensures(check_age_restriction(input, movie).is_ok() ==> input.age >= get_required_age(movie.rating))]
```

**意義**: 各検証関数（入力値検証、年齢制限チェック）が独立して正しく動作し、相互に干渉しないことを保証。

## 🔍 形式検証の実際の効果

### 1. **バグの事前発見**

従来のテストでは見つけにくい**境界値でのバグ**を発見：

```rust
// 年齢18歳のケース：高校生？大学生？
// 形式検証により、この曖昧さが明確になる
if input.age == 18 { /* どちらの料金？ */ }
```

### 2. **仕様の明確化**

形式的な仕様記述により、以下が明確になります：

- 割引の優先順位（カップル割 > シルバー割 > レディースデー）
- 年齢区分の境界値の扱い
- 追加料金の計算順序

### 3. **リファクタリングの安全性**

コードを変更する際、形式検証により**仕様違反がないこと**を自動的に確認できます。

## 🚀 実世界での応用例

### 金融システム
- **証券取引**: 注文価格の妥当性、取引手数料の正確性
- **保険**: 保険料計算の正当性、免責事項の適用

### 交通システム
- **鉄道**: 運賃計算システム、乗り継ぎ料金
- **航空**: マイレージ計算、座席クラス料金

### 医療システム
- **薬剤投与**: 投与量計算の安全性
- **診療報酬**: 点数計算の正確性

## 📈 形式検証の導入効果

### 定量的効果
- **バグ発見率**: 従来テストの2-5倍
- **修正コスト**: 本番での修正コストの1/100-1/1000
- **信頼性**: 99.9%以上の正当性保証

### 定性的効果
- **開発者の安心感**: 「証明済み」の安心感
- **顧客信頼**: 数学的保証による信頼性向上
- **保守性**: 仕様が明確なため変更が安全

## 🎓 学習リソース

### Creusot 関連
- [Creusot 公式ドキュメント](https://creusot-rs.github.io/creusot/)
- [Creusot チュートリアル](https://creusot-rs.github.io/creusot/tutorial.html)

### 形式検証一般
- 「形式手法入門」（荒木啓二郎）
- 「Software Foundations」（Pierce et al.）
- 「The TLA+ Language and Tools for Hardware and Software Engineers」

### Why3 (Creusotの基盤)
- [Why3 プラットフォーム](https://why3.lri.fr/)
- [ACSL 仕様言語](https://frama-c.com/acsl.html)

## 🔮 将来展望

### 1. **CI/CDパイプラインとの統合**
形式検証をGitHub Actionsなどに組み込み、プルリクエスト時に自動証明を実行。

### 2. **業界標準化**
金融、医療、交通などの規制産業での形式検証要求の標準化。

### 3. **AI との組み合わせ**
機械学習による証明候補の自動生成、証明戦略の最適化。

---

**形式検証は「贅沢品」ではなく、品質とセキュリティが重要なシステムでは「必需品」となりつつあります。**
このプロジェクトは、実用的なビジネスロジックを題材に、形式検証の価値と実践方法を示すものです。