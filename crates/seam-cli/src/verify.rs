//! `seam verify-witness`: runs the exact same native Rust payment statement (`seam_payment::verify` or
//! `verify_masked`) that the RISC Zero guest executes, printing only public journal fields as JSON.
//! Used by off-chain watchers so native release checks share 100% identical consensus and note-recovery
//! logic with the zkVM proof path.

use std::path::PathBuf;

use anyhow::{Context, Result, anyhow};
use clap::Args;
use seam_payment::{
    PaymentWitness,
    masked::{MaskedPaymentInput, verify_masked},
    verify,
};
use serde::Serialize;

use crate::read_secret_text;

#[derive(Args)]
pub struct VerifyWitnessArgs {
    /// Path to the JSON PaymentWitness file.
    pub witness: PathBuf,
    /// Optional published masked amount M (enables journal v2 masked verification).
    #[arg(long)]
    pub masked_amount: Option<u64>,
}

#[derive(Serialize)]
struct PublicVerificationOutput {
    ok: bool,
    version: u8,
    branch_id: u32,
    anchor: String,
    payment_ref: String,
    receiver_commitment: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    zatoshi: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    masked_amount: Option<u64>,
    journal_hex: String,
}

pub fn run(args: VerifyWitnessArgs) -> Result<()> {
    let raw = read_secret_text(&args.witness)?;
    let witness: PaymentWitness = serde_json::from_str(&raw)
        .map_err(|e| anyhow!("invalid PaymentWitness JSON (line {}, column {})", e.line(), e.column()))?;

    let out = if let Some(masked) = args.masked_amount {
        let input = MaskedPaymentInput {
            witness,
            masked_amount: masked,
        };
        let j = verify_masked(&input).map_err(|e| anyhow!("masked payment statement rejected witness: {e:?}"))?;
        PublicVerificationOutput {
            ok: true,
            version: j.version,
            branch_id: j.branch_id,
            anchor: format!("0x{}", hex::encode(j.anchor)),
            payment_ref: format!("0x{}", hex::encode(j.payment_ref)),
            receiver_commitment: format!("0x{}", hex::encode(j.receiver_commitment)),
            zatoshi: None,
            masked_amount: Some(j.masked_amount),
            journal_hex: format!("0x{}", hex::encode(j.abi_encode())),
        }
    } else {
        let j = verify(&witness).map_err(|e| anyhow!("payment statement rejected witness: {e:?}"))?;
        PublicVerificationOutput {
            ok: true,
            version: j.version,
            branch_id: j.branch_id,
            anchor: format!("0x{}", hex::encode(j.anchor)),
            payment_ref: format!("0x{}", hex::encode(j.payment_ref)),
            receiver_commitment: format!("0x{}", hex::encode(j.receiver_commitment)),
            zatoshi: Some(j.zatoshi),
            masked_amount: None,
            journal_hex: format!("0x{}", hex::encode(j.abi_encode())),
        }
    };

    println!("{}", serde_json::to_string(&out).context("serialize output")?);
    Ok(())
}
