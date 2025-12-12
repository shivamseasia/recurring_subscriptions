// scripts/create_plan.ts
import * as anchor from "@coral-xyz/anchor";
import { SystemProgram } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID } from "@solana/spl-token"; // <-- Added
import dotenv from "dotenv";
import { program, provider, planStatePda } from "./common";
import BN from "bn.js";

dotenv.config();

async function createPlan() {
  // Ensure the provider wallet is correctly set as the owner/payer
  const owner = provider.wallet.publicKey;

  // --- plan parameters ---
  // Read parameters from command line arguments (e.g., ts-node create_plan.ts 1000000 30 3)
  const priceRaw = Number(process.argv[3]) || 1_000_000; // raw token amount
  const intervalDays = Number(process.argv[4]) || 30;
  const graceDays = Number(process.argv[5]) || 3;

  // --- derive PDA ---
  const [planState, planBump] = planStatePda(owner); 

  console.log("Owner:", owner.toBase58());
  console.log("Plan State PDA:", planState.toBase58());
  console.log(`Price Raw: ${priceRaw}, Interval Days: ${intervalDays}, Grace Days: ${graceDays}`);

  // --- call program ---
  try {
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
        // *** FIX: Added missing required accounts for Anchor's `init` constraint ***
        tokenProgram: TOKEN_PROGRAM_ID, // Required by your Rust struct
        rent: anchor.web3.SYSVAR_RENT_PUBKEY, // Required for account creation/funding
      })
      .rpc();

    console.log("Plan created successfully! Transaction:", tx);
    console.log("Plan State PDA bump:", planBump);
    
  } catch (error) {
    console.error("Failed to create plan:", error);
  }
}

createPlan().catch(console.error);