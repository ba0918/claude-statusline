# claude-statusline

[English](README.md) | 日本語

Claude Code の status line 用のコマンドです。Claude Code がセッションの状態を JSON で標準入力に
渡し、このコマンドがプロンプトの下に 3 行を出力します。

```
📁 dotfiles │ 🌿 main │ mod 3 │ +182 -47 │ #42 ✓
★  Opus 5 1M · high │ 5h ▀▀▀▀▀▀ 5% 50m │ 7d ▀▀▀▀▀▀ 58% 3d10h
📜 █▌     26% 263.7K │ 💾 99% warm 47m/1h │ 💰 $6.02 │ ⏳ 16m
```

- 場所の行: プロジェクト、git のブランチと worktree、変更されたファイル、セッションで変更した行数、
  pull request とその review の状態。
- 利用枠の行: モデルと effort、5 時間と 7 日の利用枠。メーターは上半分に使用量、下半分に枠の
  経過時間を表示し、使用量が経過時間より先行していると赤になります。
- 負荷の行: context window、プロンプトキャッシュ(ヒット率、cold になるまでの時間、ミスの回数と
  原因)、費用、経過時間。

入力にない項目は表示しません。型の違う項目も表示せず、`❗` で始まる最後の行にその項目名を
表示します。幅が足りないときは詳細から省き、それでも収まらない行は `…` で切り詰めます。

## インストール

[Releases](https://github.com/ba0918/claude-statusline/releases) から
`x86_64-unknown-linux-musl` のアーカイブをダウンロードして `claude-statusline` を `PATH` の通った
場所に置くか、mise でインストールします。

```sh
mise use -g github:ba0918/claude-statusline
```

続けて、`~/.claude/settings.json` で status line のコマンドに指定します。

```json
{
  "statusLine": {
    "type": "command",
    "command": "claude-statusline"
  }
}
```

## 設定

| 環境変数 | 効果 |
|---|---|
| `NO_COLOR`、`STATUSLINE_NO_COLOR` | 空でなければ、色とメーターを表示しません。 |
| `COLUMNS` | 端末の幅です。行はこれより 1 桁少ない幅に収めます。未設定のときは tmux のペインの幅、または端末の幅を使います。 |

## claude-mods の mod

出力には、[claude-mods](https://github.com/ba0918/claude-mods) リポジトリの mod 向けのマーカーが
含まれます。この mod はキャッシュの期限を毎秒カウントダウンし、Fable の利用枠を追加します。
mod がなければ、マーカーは何も表示しません。

## ライセンス

MIT または Apache-2.0 のどちらかを選べます。[LICENSE-MIT](LICENSE-MIT) と
[LICENSE-APACHE](LICENSE-APACHE) を参照してください。

文字幅の表は Unicode Character Database から作っています。そのライセンスの表記は
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) にあり、リリースのアーカイブにも同梱しています。
