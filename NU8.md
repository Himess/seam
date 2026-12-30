# Zcash NU8 (`0x42E13092`) Upgrade Notes for Seam

This branch (`nu8`) upgrades `seam-payment`, `seam-chain`, `seam-cli`, and both RISC Zero 3.1.0 zkVM guests (`payment`, `payment-masked`) to support Zcash **NU8 (`0x42E13092`, Ironwood-only v6/v7)** on both Testnet (activation height `4,726,000`) and Mainnet (activation height `3,685,000`).

## Summary of Changes

1. **NU8 Crate Upgrade (`Cargo.toml`, `zkvm/guest*/Cargo.toml`)**
   - `zcash_primitives 0.32.1`, `zcash_protocol 0.12.1`, `orchard 0.17.0`, `sapling-crypto 0.10.0`, `zcash_keys 0.18.1`, `zcash_address 0.15.1`, `zip321 0.11.0`, `zcash_client_backend 0.26.0`, `pczt 0.11.0`.
   - Note: `orchard 0.17.0` requires `pasta_curves ^0.6.2` (`0.6.4`), so the pre-NU8 vendored `zkvm/vendor/pasta_curves` (`0.6.1`) patch is bypassed by Cargo until rebased onto `0.6.4`.

2. **Consensus Rules & Transaction Version v7 (`crates/seam-payment/src/{chain.rs,lib.rs}`)**
   - Added `NU8_BRANCH_ID = 0x42E1_3092` to `TESTNET` and `MAINNET`.
   - `check_payment_transaction_on` accepts both `TxVersion::V6` and NU8 `TxVersion::V7` (`check_v7_consensus_rules()`), enforcing non-coinbase, Ironwood-only (rejecting transparent, sprout, sapling, orchard, and uninterpreted bundles).
   - Verified against ZIP 248 / ZIP 280: PoW, Equihash (200,9), 1487-byte headers, txid/auth Merkle roots, and `blockCommitments` remain unchanged under NU8.

3. **NU8 Network, P2P, Lightwalletd & Fee Fixes (`crates/seam-chain/src/`)**
   - **`network.rs` / `p2p.rs`**: Added NU8 epochs (`4,726,000` testnet / `3,685,000` mainnet) and updated P2P protocol versions (`170_200` testnet / `170_210` mainnet) so Zebra 8.x nodes accept header sync handshakes.
   - **`lwd.rs` (`PoolType::PqTransparent`)**: Added `service::PoolType::PqTransparent` to `ALL_POOLS` (length 5). Without this, `lightwalletd` omits NU8 post-quantum transparent transactions (first observed at Testnet block `4,727,778`), failing block-summary completeness checks.
   - **`locate.rs`**: Updated `tx.auth_commitment(&())?` for `zcash_primitives 0.32`.
   - **`pay.rs`**: Updated ZIP 317 Revision 2 fee calculation (`zip317::marginal_fee(params, target_height)` = 1,000 zatoshi/action -> 2,000 min fee) and `Signer::new(pczt, network_type)`.
   - **`witness.rs` / `seam-cli`**: Added `--uivk-file` (ZIP 316 UIVK payer-side trial decryption) and `seam verify-witness <witness.json> [--masked-amount <M>]` CLI subcommand running the identical Rust statement as the zkVM guest.

## Live Verification on Zcash NU8 Testnet (`0x42E13092`) & BSC Testnet (Chain 97)

- Rust tests: `seam-chain` **29/29 PASS**, `seam-payment --all-features` **21/21 PASS**, `seam-cli` **14/14 PASS**, `fixture` **5/5 PASS**.
- Built RISC Zero 3.1.0 NU8 Testnet guests:
  - `payment-test`: `0xf3ccc7f740d8c8b609b05414444e50092004fe29ba25296b85d8c19c90dd6c7d` (`sha256: 5d875844bc81f43faa9c54714376a00a4f5204c4a73efb5e668125f0f90e0458`)
  - `payment-masked-test`: `0x738bfeaebe350b2ab29d96fe0b3d7f2176b573f65bfd338bc3fe46f42a98de1e` (`sha256: ebea854e138e59c0b4a725d4a7452fe55adbacb29cb108567dde69d0b87f12db`)
- Proved real NU8 Testnet masked payment (`0.003 TAZ`, mined block `4,762,302`, anchor `4,762,303`, `69,468,160` cycles, 265 `po2=18` segments) on local RTX 3060 Ti CUDA (`3,111.6s`) + Docker Groth16 wrap (`467.8s`, selector `0xe71e6620`).
- Verified live on BSC Testnet (Chain 97) via `RiscZeroGroth16Verifier 3.1.0` (`0xB02f18E3270a2468Be03d1c57DC90e9605Eb19e6`) + `ZcashMaskedPaymentVerifier` (`0x62c83ED3b162774b414d56e30C81e8640FD93168`) + `ZeckoutOrders.prove()` (`0xb52eb213…bccf`, `349,890 gas`) + `finalize()` (`0x51988c39…d2a7`, `91,475 gas`, `Settled(PaymentProven)`).
