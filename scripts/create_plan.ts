// scripts/create_plan.ts
import * as anchor from "@coral-xyz/anchor";
import { SystemProgram } from "@solana/web3.js";
import dotenv from "dotenv";
import { program, provider, planStatePda } from "./common";
import BN from "bn.js";

dotenv.config();

async function createPlan() {
  const owner = provider.wallet.publicKey;

  // --- plan parameters (Removed planIndex) ---
  const priceRaw = Number(process.argv[3]) || 1_000_000; // raw token amount
  const intervalDays = Number(process.argv[4]) || 30;
  const graceDays = Number(process.argv[5]) || 3;

  // --- derive PDA ---
  // Now passes the owner's public key as required by the updated common.ts helper
  const [planState, planBump] = planStatePda(owner); 

  console.log("Owner:", owner.toBase58());
  console.log("Plan State PDA:", planState.toBase58());
  console.log(`Price Raw: ${priceRaw}, Interval Days: ${intervalDays}, Grace Days: ${graceDays}`);

  // --- call program ---
  const tx = await program.methods
    .createPlan(
      new BN(priceRaw),      
      new BN(intervalDays),  
      new BN(graceDays)       
    )
    .accounts({
      owner,
      planState,
      systemProgram: SystemProgram.programId,
      // NOTE: Your Rust code requires token_program and rent, but they default to 
      // the correct IDs when omitted unless you need to explicitly pass them.
      // If the RPC call fails after this fix, you may need to add them here.
    })
    .rpc();

  console.log("Plan created successfully! Transaction:", tx);
  console.log("Plan State PDA bump:", planBump);
}

createPlan().catch(console.error);