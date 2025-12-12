// scripts/initialize.ts
import * as anchor from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID } from "@solana/spl-token";
import dotenv from "dotenv";
import { program, provider } from "./common";

dotenv.config();

async function initialize() {
  const owner = provider.wallet.publicKey;

  // Example: generate plan vault mint for payments
  const mint = Keypair.generate();

  // Compute PDAs for the program
  const [planVaultPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("vault"), mint.publicKey.toBuffer()],
    program.programId
  );

  console.log("Owner wallet:", owner.toBase58());
  console.log("Vault PDA:", planVaultPda.toBase58());
  console.log("Vault Mint:", mint.publicKey.toBase58());

  const tx = await program.methods
    .initialize()
    .accounts({
      owner,
      vaultMint: mint.publicKey,
      vault: planVaultPda,
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
      rent: anchor.web3.SYSVAR_RENT_PUBKEY,
    })
    .rpc();

  console.log("Initialization complete! Transaction:", tx);
  console.log("\nIMPORTANT: Save this mint address for your plans:");
  console.log("VAULT_MINT=" + mint.publicKey.toBase58());
}

initialize().catch(console.error);
