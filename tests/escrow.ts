import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import type { Escrow } from "../target/types/escrow";
import { Connection, Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";
import { BN } from "bn.js";
import dotenv from "dotenv";
import {ObjectId} from "bson";
import { ASSOCIATED_TOKEN_PROGRAM_ID, getAssociatedTokenAddress, getAssociatedTokenAddressSync, TOKEN_2022_PROGRAM_ID, TOKEN_PROGRAM_ID } from "@solana/spl-token";
import { expect } from "chai";

dotenv.config({ path: "./tests/.env" });

describe("escrow", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.escrow as Program<Escrow>;

  const makerKeypair = Keypair.fromSecretKey(bs58.decode(process.env.MAKER_KEYPAIR));
  const takerKeypair = Keypair.fromSecretKey(bs58.decode(process.env.TAKER_KEYPAIR));
  const mint = new PublicKey(process.env.MINT_ADDRESS);
  const decimals = new BN(10).pow(new BN(9));
  const OFFER_ID = new ObjectId("68f404edd9f93e166398c160");

  const connection = new Connection("https://api.devnet.solana.com");

  // it("Initialize Escrow", async() => {
  //   console.log(makerKeypair.publicKey);
  //   console.log(takerKeypair.publicKey);

  //   const makerATA = getAssociatedTokenAddressSync(mint, makerKeypair.publicKey, false, TOKEN_2022_PROGRAM_ID);

  //   console.log("MAKER ATA: " + makerATA);
    
  //   const [offerAccount, bump] = PublicKey.findProgramAddressSync(
  //       [Buffer.from("offer"), makerKeypair.publicKey.toBuffer(), OFFER_ID.id], 
  //       program.programId
  //   );

  //   const vault = await getAssociatedTokenAddress(mint, offerAccount, true, TOKEN_2022_PROGRAM_ID);

  //   console.log(OFFER_ID.id);
  //   console.log(Array.from(OFFER_ID.id));

  //   const offerAccountInfo = await connection.getAccountInfo(offerAccount);
    
  //   if (!offerAccountInfo) {
  //     let tx = await program.methods
  //       .initializeEscrow(Array.from(OFFER_ID.id), takerKeypair.publicKey, new BN(1).mul(decimals), 9)
  //       .accounts({
  //         maker: makerKeypair.publicKey,
  //         makerTokenAccount: makerATA,
  //         mintAccount: mint,
  //         offerAccount: offerAccount,
  //         vault: vault,
  //         systemProgram: SystemProgram.programId,
  //         tokenProgram: TOKEN_2022_PROGRAM_ID,
  //         associatedTokenTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID
  //       })
  //       .signers([makerKeypair])
  //       .rpc();

  //     console.log(tx);
  //   }
  //   const offerAccountData = await program.account.offerAccount.fetch(offerAccount);
    
  //   expect(offerAccountData.maker.equals(makerKeypair.publicKey)).to.be.true;
  //   expect(offerAccountData.taker.equals(takerKeypair.publicKey)).to.be.true;
  //   expect(offerAccountData.mint.equals(mint)).to.be.true;
  //   expect(offerAccountData.decimals).to.equal(9);
  //   expect(offerAccountData.amount.toNumber()).to.equal((new BN(1).mul(decimals)).toNumber());
  //   expect(offerAccountData.id).to.deep.equal(Array.from(OFFER_ID.id));
  // });

  // it("Claim Escrow", async() => {
  //   const takerATA = getAssociatedTokenAddressSync(mint, takerKeypair.publicKey, false, TOKEN_2022_PROGRAM_ID);
    
  //   const [offerAccount, bump] = PublicKey.findProgramAddressSync(
  //       [Buffer.from("offer"), makerKeypair.publicKey.toBuffer(), OFFER_ID.id], 
  //       program.programId
  //   );

  //   const vault = await getAssociatedTokenAddress(mint, offerAccount, true, TOKEN_2022_PROGRAM_ID);

  //   const offerAccountInfo = await connection.getAccountInfo(offerAccount);
  //   if (offerAccountInfo) {
  //     let tx = await program.methods
  //       .claimEscrow(Array.from(OFFER_ID.id))
  //       .accounts({
  //         maker: makerKeypair.publicKey,
  //         taker: takerKeypair.publicKey,
  //         takerTokenAccount: takerATA,
  //         mintAccount: mint,
  //         offerAccount: offerAccount,
  //         vault: vault,
  //         systemProgram: SystemProgram.programId,
  //         tokenProgram: TOKEN_2022_PROGRAM_ID,
  //         associatedTokenTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID 
  //       })
  //       .signers([takerKeypair])
  //       .rpc();

  //     console.log(tx);
  //     }  
  // });

  it("Cancel Escrow", async() => {
    const makerATA = getAssociatedTokenAddressSync(mint, makerKeypair.publicKey, false, TOKEN_2022_PROGRAM_ID);
    
    const [offerAccount, bump] = PublicKey.findProgramAddressSync(
        [Buffer.from("offer"), makerKeypair.publicKey.toBuffer(), OFFER_ID.id], 
        program.programId
    );

    const vault = await getAssociatedTokenAddress(mint, offerAccount, true, TOKEN_2022_PROGRAM_ID);

    const offerAccountInfo = await connection.getAccountInfo(offerAccount);
    if (offerAccountInfo) {
      let tx = await program.methods
        .cancelEscrow(Array.from(OFFER_ID.id))
        .accounts({
          maker: makerKeypair.publicKey,
          makerTokenAccount: makerATA,
          mintAccount: mint,
          offerAccount: offerAccount,
          vault: vault,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          associatedTokenTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID 
        })
        .signers([makerKeypair])
        .rpc();

        console.log(tx);
      }  
  });
});
