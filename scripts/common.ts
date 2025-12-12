// common.ts
import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import idl from "../target/idl/recurring_subscriptions.json";
import dotenv from "dotenv";

dotenv.config();

// ----------------------
// Anchor provider & program
// ----------------------
export const provider = anchor.AnchorProvider.env();
anchor.setProvider(provider);

export const program = new anchor.Program(
  idl as any,
  provider
);

// ----------------------
// PDA helpers
// ----------------------

/**
 * Plan state PDA: seeds = ["plan", owner pubkey]
 * Matches Rust: seeds = [PLAN_SEED, owner.key().as_ref()]
 */
export const planStatePda = (owner: PublicKey) => {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("plan"), owner.toBuffer()], // Use owner's buffer as the only unique seed
    program.programId
  );
};

// Subscription state PDA: seeds = ["subscription", plan, subscriber]
export const subscriptionStatePda = (plan: PublicKey, subscriber: PublicKey) => {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("subscription"), plan.toBuffer(), subscriber.toBuffer()],
    program.programId
  );
};

// Vault PDA: seeds = ["vault", plan, bump]
export const vaultPda = (plan: PublicKey, bump: number) => {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("vault"), plan.toBuffer(), Buffer.from([bump])],
    program.programId
  );
};