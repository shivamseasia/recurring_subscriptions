import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import dotenv from "dotenv";
import { program, provider, subscriptionStatePda } from "./common";

dotenv.config();

async function subscribe() {
  const subscriber = provider.wallet.publicKey;
  const planState = new PublicKey(process.argv[2]); // pass planState PDA as arg
  const [subscriptionState, bump] = subscriptionStatePda(planState, subscriber);

  console.log("Subscriber:", subscriber.toBase58());
  console.log("Plan State:", planState.toBase58());
  console.log("Subscription PDA:", subscriptionState.toBase58());

  const tx = await program.methods
    .subscribe()
    .accounts({
      subscriber,
      planState,
      subscriptionState,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();

  console.log("Subscribed successfully! Transaction:", tx);
  console.log("Subscription PDA bump:", bump);
}

subscribe().catch(console.error);
