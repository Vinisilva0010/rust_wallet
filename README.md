# 🔐 Rust HD Wallet Generator (CLI)

A command-line tool that generates Hierarchical Deterministic (HD) wallets compliant with **BIP39** standards.
This project demonstrates secure random number generation and cryptographic seed derivation using Rust.

## 🚀 Features

- **Secure Entropy**: Uses `rand::thread_rng` (OS-level randomness) to generate the initial secret.
- **BIP39 Compliance**: Generates a standard 12-word mnemonic phrase compatible with MetaMask, Ledger, and Trezor.
- **Seed Derivation**: Converts the mnemonic into a 512-bit binary seed (hex encoded) for key generation.

## 🛠️ Usage

Simply run the tool in your terminal:

```bash
cargo run
Output Example
Plaintext

1. Entropia Gerada:
   8589d3247209014929cdab3d0ac5ed19

2. SEU MNEMÔNICO:
   machine excess simple tomato mosquito pig poet rely dial file kitten cricket

3. Seed Hexadecimal:
   b6f0ed3b82501768ffd5e3116331ca34f54c4f76...
⚠️ Security Note
This tool is for educational purposes and portfolio demonstration. Always review code before using it for real assets.

Built with ❤️ in Rust.