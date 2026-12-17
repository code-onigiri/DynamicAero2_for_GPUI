# DynamicAero2 for GPUI

[DynamicAero2](https://github.com/manju-summoner/DynamicAero2) v1.3.0 のテーマとコントロールの一部を、Rust の GPUI 0.2.2 に移植したライブラリです。

- NormalColor、Black、Dark、Light の4テーマ
- ボタン、ComboBox、チェックボックス、ラジオボタン、トグル、スライダー、Expander、タブ
- ツールバー、ステータスバー、リスト、グループボックス、ツールチップ、プログレスバー
- メニューバー、ポップアップメニュー、色見本、シーク用・数値編集用スライダー
- 選択、クリップボード、IME、右クリックメニュー、プレースホルダーに対応した単行テキスト入力

## ギャラリーを起動

Linux でリポジトリのルートから実行します。Nix の開発環境には Rust、ネイティブ依存ライブラリ、日本語フォントが含まれます。

```sh
nix develop --command cargo run --locked --example control_gallery
```

ギャラリーでは4テーマと部品の状態を切り替えられます。「プロパティ」では、行の配置や数値欄、スライダー、トグルの組み合わせを確認できます。

```sh
nix develop --command cargo test --locked --all-targets
```

## ライブラリを使う

GPUI 0.2.2 を使うアプリの `Cargo.toml` に、クローンしたライブラリを指定します。

```toml
[dependencies]
dynamic-aero2-for-gpui = { path = "../DynamicAero2_for_GPUI" }
```

GPUI 0.2.2 が間接的に使う xattr 0.2.3 には、現在のLinux向け互換修正を同梱しています。Linuxで組み込む場合は、利用側ワークスペースのルートに以下を指定します。

```toml
[patch.crates-io]
xattr = { path = "../DynamicAero2_for_GPUI/vendor/xattr" }
```

```rust
use dynamic_aero2_for_gpui::{ThemeKind, controls};

let theme = ThemeKind::Dark;
let preview_button = controls::button("preview", "プレビュー", theme);
```

選択値や開閉状態、クリック後の処理はアプリ側で所有します。編集可能な単行入力には `text_input::TextInput` を使い、起動時に `text_input::bind_keys(cx)` を登録します。

## テーマリソース

`assets/themes.json` は、[固定のXAMLソース](upstream/README.md)から生成しています。元のキー名で色を取得でき、ブラシの不透明度、明示的なNull、グラデーションの停止点を保持しています。GPUI用のアクセサーはグラデーションの両端の色を返します。

```sh
python3 tools/extract_aero_theme.py
```

GUIの起動先や描画時間の確認には `DYNAMIC_AERO_TIMINGS=1` を使用できます。第三者のコードとライセンスは [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) を参照してください。
