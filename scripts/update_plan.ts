// scripts/update_plan.ts
import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import dotenv from "dotenv";
import { program, provider, planStatePda } from "./common";

dotenv.config();

async function updatePlan() {
  const owner = provider.wallet.publicKey;
  const planIndex = Number(process.argv[2]);
  const newPriceRaw = Number(process.argv[3]);
  const newIntervalDays = Number(process.argv[4]);
  const newGraceDays = Number(process.argv[5]);

  const [planState] = planStatePda(owner);

  console.log("Updating plan:", planIndex);
  console.log("Plan State PDA:", planState.toBase58());
  console.log(`New Price: ${newPriceRaw}, Interval: ${newIntervalDays}, Grace: ${newGraceDays}`);

  const tx = await program.methods
    .updatePlan(new anchor.BN(newPriceRaw), newIntervalDays, newGraceDays)
    .accounts({
      owner,
      planState,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();

  console.log("Plan updated successfully! Transaction:", tx);
}

updatePlan().catch(console.error);
