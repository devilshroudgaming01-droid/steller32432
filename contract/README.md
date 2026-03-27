# Soroban Project

## Project Structure

This repository uses the recommended structure for a Soroban project:

```text
# 🎮 Stellar Gaming Leaderboard

A decentralized gaming leaderboard system built on the Stellar blockchain using a WASM smart contract.  
This project ensures fair, transparent, and tamper-proof ranking of players across games.

---

## 🚀 Live Contract

- Contract Address:  
  CBFLH7VSRKWVW4DNG2VMSRSUOWGOQDOBKSR7F2FL3PA5PUBP5VJGYWTR

- Network: Testnet  
- Explorer: https://stellar.expert/explorer/testnet/contract/CBFLH7VSRKWVW4DNG2VMSRSUOWGOQDOBKSR7F2FL3PA5PUBP5VJGYWTR

---

## 💡 Project Idea

Traditional gaming leaderboards can be:
- Manipulated by admins  
- Lacking transparency  
- Centralized  

This project solves that using blockchain:

- Scores stored on-chain  
- No cheating or tampering  
- Fully transparent  
- Trustless system  

---

## 🧠 How It Works

1. Players submit their scores  
2. Smart contract validates and stores the score  
3. Leaderboard updates automatically  
4. Anyone can view rankings publicly  

---

## ⚙️ Features

- On-chain leaderboard tracking  
- Immutable score storage  
- Fast and low-cost transactions (Stellar)  
- Public verification of results  
- Fair competition environment  

---

## 🏗️ Tech Stack

- Blockchain: Stellar (Soroban)  
- Smart Contract: WASM  
- Language: Rust (Soroban SDK)  
- Explorer: Stellar Expert  

---

## 📦 Contract Functions (Example)

```rust
submit_score(player: Address, score: u32)
get_leaderboard() -> Vec<(Address, u32)>
get_player_score(player: Address) -> u32
CBFLH7VSRKWVW4DNG2VMSRSUOWGOQDOBKSR7F2FL3PA5PUBP5VJGYWTR
<img width="1915" height="883" alt="image" src="https://github.com/user-attachments/assets/411ea46b-5336-4bc3-9527-046fa192c166" />
