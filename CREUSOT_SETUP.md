# 🔧 Creusotセットアップガイド

## インストール手順

### 1. 前提条件のインストール

#### OCamlとOPAM
```bash
# macOS
brew install opam
opam init
eval $(opam env)

# Ubuntu/Debian
sudo apt update
sudo apt install opam
opam init
eval $(opam env)
```

#### Why3（証明プラットフォーム）
```bash
opam install why3
```

#### Z3（SMTソルバー）
```bash
# macOS
brew install z3

# Ubuntu/Debian
sudo apt install z3
```

### 2. Why3の設定

```bash
# ソルバーの自動検出
why3 config detect

# 利用可能なソルバー確認
why3 --list-provers
```

期待される出力例：
```
Known provers:
  Z3 4.12.2 (z3)
  Alt-Ergo 2.4.3 (alt-ergo)
  CVC4 1.8 (cvc4)
```

### 3. Creusotのインストール

```bash
# 最新版をGitHubからインストール
cargo install --git https://github.com/creusot-rs/creusot creusot

# 特定バージョンの場合
cargo install --git https://github.com/creusot-rs/creusot --tag v0.6.0 creusot
```

### 4. 動作確認

```bash
creusot --version
why3 --version
z3 --version
```

## プロジェクトでの使用方法

### 1. Creusot仕様の有効化

以下のファイルでコメントアウトを解除：

#### `src/price.rs`
```rust
// 変更前
// use creusot_contracts::*;

// 変更後
use creusot_contracts::*;
```

```rust
// 変更前
// #[requires(input.valid())]
// #[ensures(result >= 0)]

// 変更後
#[requires(input.valid())]
#[ensures(result >= 0)]
```

#### `src/spec.rs`
```rust
// 変更前
// use creusot_contracts::*;
// #[predicate]

// 変更後
use creusot_contracts::*;
#[predicate]
```

### 2. 形式検証の実行

```bash
# プロジェクトディレクトリで実行
cargo creusot
```

### 3. 出力例

成功時：
```
[INFO] Generating Why3 file: target/creusot/movie_price_proof.mlw
[INFO] Running Why3 verification
[INFO] All verification conditions proved successfully
```

### 4. 証明が失敗した場合

```bash
# 詳細なログで実行
cargo creusot -v

# 特定の関数のみ検証
cargo creusot --function compute_price
```

## トラブルシューティング

### よくあるエラー

#### 1. "Why3 not found"
```bash
# PATHを確認
echo $PATH
# opam環境を再読み込み
eval $(opam env)
```

#### 2. "No SMT solver found"
```bash
# Z3が正しくインストールされているか確認
which z3
# Why3の設定を再実行
why3 config detect
```

#### 3. "Verification condition not proved"
- 仕様が厳しすぎる可能性
- 実装にバグがある可能性
- より弱い仕様で段階的に検証

### デバッグ方法

```bash
# Why3ファイルの生成のみ
cargo creusot --gen-only

# 生成されたファイルを確認
ls target/creusot/
cat target/creusot/movie_price_proof.mlw
```

### 段階的検証

最初は簡単な仕様から始めて、徐々に複雑にする：

```rust
// 段階1: 基本的な非負性のみ
#[ensures(result >= 0)]
pub fn compute_price(input: &TicketInput) -> u32

// 段階2: 入力検証を追加
#[requires(input.valid())]
#[ensures(result >= 0)]
pub fn compute_price(input: &TicketInput) -> u32

// 段階3: より詳細な仕様
#[requires(input.valid())]
#[ensures(result >= 0)]
#[ensures(result <= 4000)] // 最大料金の上限
pub fn compute_price(input: &TicketInput) -> u32
```

## 参考リンク

- [Creusot公式ドキュメント](https://creusot-rs.github.io/creusot/)
- [Why3ドキュメント](https://why3.lri.fr/)
- [Z3ソルバー](https://github.com/Z3Prover/z3)
- [Creusotチュートリアル](https://creusot-rs.github.io/creusot/tutorial.html)