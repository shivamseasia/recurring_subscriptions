import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID } from "@solana/spl-token";
import dotenv from "dotenv";
import { program, provider, subscriptionStatePda } from "./common";

dotenv.config();

async function chargeSubscription() {
  const subscriber = new PublicKey(process.argv[2]);
  const planState = new PublicKey(process.argv[3]);
  const userTokenAccount = new PublicKey(process.argv[4]);
  const vaultTokenAccount = new PublicKey(process.argv[5]);

  const [subscriptionState] = subscriptionStatePda(planState, subscriber);

  console.log("Charging subscription for:", subscriber.toBase58());
  console.log("Plan:", planState.toBase58());
  console.log("Subscription PDA:", subscriptionState.toBase58());
  console.log("User token account:", userTokenAccount.toBase58());
  console.log("Vault token account:", vaultTokenAccount.toBase58());

  const tx = await program.methods
    .chargeSubscription()
    .accounts({
      subscriber,
      planState,
      subscriptionState,
      userTokenAccount,
      vaultTokenAccount,
      tokenProgram: TOKEN_PROGRAM_ID,
    })
    .rpc();

  console.log("Subscription charged! Transaction:", tx);
}

chargeSubscription().catch(console.error);
