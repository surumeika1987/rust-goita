# goita

goita は、日本のゲーム「ごいた」の**駒等の基本ロジック、ゲーム進行ロジック、公開 API**を提供する Rust クレートです。  
詳細はDocsを確認してください。  

[English README](./README.md)

## 主な機能

- `Board`: 盤面の型
- `Piece`: 駒の型
- `PlayerAction`: プレイヤーの行動
- `GoitaGame`: ゲーム全体の進行管理
- `GoitaRound`: ラウンド単位の進行管理
- `GoitaRule`: ルール設定
- `ApplyResult` / `DealEvent` / `RoundResult` / `GameResult`: ゲーム進行イベントや結果の型

## ライセンス

このプロジェクトは**MIT License**です。  
