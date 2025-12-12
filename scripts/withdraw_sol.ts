import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import dotenv from "dotenv";
import { program, provider, vaultPda } from "./common";

dotenv.config();

async function withdrawSol() {
  const owner = provider.wallet.publicKey;
  const planState = new PublicKey(process.argv[2]);
  const planBump = Number(process.argv[3]);
  const amount = Number(process.argv[4]); // lamports

  const [vault] = vaultPda(planState, planBump);

  console.log("Owner:", owner.toBase58());
  console.log("Plan State:", planState.toBase58());
  console.log("Vault PDA:", vault.toBase58());
  console.log("Amount to withdraw:", amount);

  const tx = await program.methods
    .withdrawSol(new anchor.BN(amount))
    .accounts({
      owner,
      planState,
      vault,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();

  console.log("SOL withdrawn! Transaction:", tx);
}

withdrawSol().catch(console.error);
