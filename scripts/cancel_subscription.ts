import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import dotenv from "dotenv";
import { program, provider, subscriptionStatePda } from "./common";

dotenv.config();

async function cancelSubscription() {
  const subscriber = provider.wallet.publicKey;
  const planState = new PublicKey(process.argv[2]);
  const [subscriptionState] = subscriptionStatePda(planState, subscriber);

  console.log("Canceling subscription for:", subscriber.toBase58());
  console.log("Plan State:", planState.toBase58());
  console.log("Subscription PDA:", subscriptionState.toBase58());

  const tx = await program.methods
    .cancelSubscribe()
    .accounts({
      subscriber,
      planState,
      subscriptionState,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();

  console.log("Subscription canceled! Transaction:", tx);
}

cancelSubscription().catch(console.error);
