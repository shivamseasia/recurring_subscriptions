// scripts/withdraw_token.ts
import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID } from "@solana/spl-token";
import dotenv from "dotenv";
import { program, provider, vaultPda } from "./common";

dotenv.config();

async function withdrawToken() {
  const owner = provider.wallet.publicKey;
  const planIndex = Number(process.argv[2]);
  const planBump = Number(process.argv[3]);
  const amountRaw = Number(process.argv[4]); // token units
  const userTokenAccount = new PublicKey(process.argv[5]);

  const [vault] = vaultPda(new PublicKey(process.env.PLAN_STATE!), planBump);

  console.log("Owner:", owner.toBase58());
  console.log("Vault PDA:", vault.toBase58());
  console.log("User token account:", userTokenAccount.toBase58());
  console.log("Amount to withdraw (raw):", amountRaw);

  const tx = await program.methods
    .withdrawToken(new anchor.BN(amountRaw))
    .accounts({
      owner,
      planState: new PublicKey(process.env.PLAN_STATE!),
      vault,
      ownerTokenAccount: userTokenAccount,
      tokenProgram: TOKEN_PROGRAM_ID,
    })
    .rpc();

  console.log("Tokens withdrawn! Transaction:", tx);
}

withdrawToken().catch(console.error);
