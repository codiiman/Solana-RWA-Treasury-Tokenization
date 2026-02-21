import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { 
  TOKEN_2022_PROGRAM_ID, 
  getAssociatedTokenAddressSync,
  createAssociatedTokenAccountInstruction,
  createInitializeMint2Instruction,
  createMintToInstruction,
  MINT_SIZE,
  getMinimumBalanceForRentExemptMint,
} from "@solana/spl-token";
import { 
  PublicKey, 
  Keypair, 
  SystemProgram, 
  SYSVAR_RENT_PUBKEY,
  LAMPORTS_PER_SOL,
} from "@solana/web3.js";
import { expect } from "chai";
import { SolanaRwaTreasuryTokenization } from "../target/types/solana_rwa_treasury_tokenization";

describe("solana-rwa-treasury-tokenization", () => {
  // Configure the client
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.SolanaRwaTreasuryTokenization as Program<SolanaRwaTreasuryTokenization>;
  
  // Test accounts
  const admin = provider.wallet;
  const user = Keypair.generate();
  const attester = Keypair.generate();
  const treasury = Keypair.generate();
  const yieldOracle = Keypair.generate(); // Stub oracle
  
  // PDAs
  let globalConfigPda: PublicKey;
  let tokenVaultStatePda: PublicKey;
  let complianceStatePda: PublicKey;
  let mint: Keypair;
  let userTokenAccount: PublicKey;
  
  before(async () => {
    // Airdrop SOL to test accounts
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(user.publicKey, 2 * LAMPORTS_PER_SOL)
    );
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(attester.publicKey, 2 * LAMPORTS_PER_SOL)
    );
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(treasury.publicKey, 2 * LAMPORTS_PER_SOL)
    );
    
    // Derive PDAs
    [globalConfigPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("global_config")],
      program.programId
    );
    
    // Create mint keypair
    mint = Keypair.generate();
    
    [tokenVaultStatePda] = PublicKey.findProgramAddressSync(
      [Buffer.from("token_vault"), mint.publicKey.toBuffer()],
      program.programId
    );
    
    [complianceStatePda] = PublicKey.findProgramAddressSync(
      [Buffer.from("compliance")],
      program.programId
    );
    
    // Get user token account address
    userTokenAccount = getAssociatedTokenAddressSync(
      mint.publicKey,
      user.publicKey,
      false,
      TOKEN_2022_PROGRAM_ID
    );
  });

  it("Initializes the protocol", async () => {
    try {
      // Create mint account (simplified - in production would use Token-2022 extensions)
      const mintRent = await getMinimumBalanceForRentExemptMint(provider.connection);
      
      const tx = new anchor.web3.Transaction().add(
        anchor.web3.SystemProgram.createAccount({
          fromPubkey: admin.publicKey,
          newAccountPubkey: mint.publicKey,
          space: MINT_SIZE,
          lamports: mintRent,
          programId: TOKEN_2022_PROGRAM_ID,
        }),
        createInitializeMint2Instruction(
          mint.publicKey,
          9, // decimals
          tokenVaultStatePda, // mint authority (PDA)
          null, // freeze authority
          TOKEN_2022_PROGRAM_ID
        )
      );
      
      await provider.sendAndConfirm(tx, [admin.payer, mint]);
      
      // Initialize protocol
      await program.methods
        .initialize(
          new anchor.BN(50), // 0.5% protocol fee (50 bps)
          new anchor.BN(1000), // min mint: 1000 base units
          new anchor.BN(1000), // min redeem: 1000 base units
          new anchor.BN(3600) // oracle staleness: 1 hour
        )
        .accounts({
          admin: admin.publicKey,
          mint: mint.publicKey,
          globalConfig: globalConfigPda,
          tokenVaultState: tokenVaultStatePda,
          complianceState: complianceStatePda,
          yieldOracle: yieldOracle.publicKey,
          navOracle: null,
          treasury: treasury.publicKey,
          attester: attester.publicKey,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .rpc();
      
      // Verify initialization
      const globalConfig = await program.account.globalConfig.fetch(globalConfigPda);
      expect(globalConfig.admin.toString()).to.equal(admin.publicKey.toString());
      expect(globalConfig.protocolFeeBps.toNumber()).to.equal(50);
      expect(globalConfig.paused).to.be.false;
      
      const tokenVaultState = await program.account.tokenVaultState.fetch(tokenVaultStatePda);
      expect(tokenVaultState.mint.toString()).to.equal(mint.publicKey.toString());
      expect(tokenVaultState.totalSupply.toNumber()).to.equal(0);
      
      console.log("✓ Protocol initialized successfully");
    } catch (err) {
      console.error("Initialization error:", err);
      throw err;
    }
  });

  it("Updates yield oracle", async () => {
    // Set yield rate to 5.25% APY (52500000 in scaled format)
    const yieldRate = new anchor.BN(52500000); // 5.25%
    
    await program.methods
      .updateYieldOracle(yieldRate, false) // Don't accrue yet
      .accounts({
        admin: admin.publicKey,
        globalConfig: globalConfigPda,
        tokenVaultState: tokenVaultStatePda,
        mint: mint.publicKey,
        yieldOracle: yieldOracle.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    
    const tokenVaultState = await program.account.tokenVaultState.fetch(tokenVaultStatePda);
    expect(tokenVaultState.currentYieldRate.toNumber()).to.equal(52500000);
    
    console.log("✓ Yield oracle updated");
  });

  it("Mints tokens when underlying assets are deposited", async () => {
    // Create user token account if it doesn't exist
    try {
      const createATA = createAssociatedTokenAccountInstruction(
        user.publicKey,
        userTokenAccount,
        user.publicKey,
        mint.publicKey,
        TOKEN_2022_PROGRAM_ID
      );
      
      await provider.sendAndConfirm(
        new anchor.web3.Transaction().add(createATA),
        [user]
      );
    } catch (err) {
      // Account might already exist, that's okay
    }
    
    // Deposit $10,000 worth of underlying assets (1,000,000 base units if 1 unit = $0.01)
    const underlyingAmount = new anchor.BN(1_000_000);
    
    await program.methods
      .mint(underlyingAmount)
      .accounts({
        user: user.publicKey,
        attester: attester.publicKey,
        globalConfig: globalConfigPda,
        tokenVaultState: tokenVaultStatePda,
        mint: mint.publicKey,
        userTokenAccount: userTokenAccount,
        treasuryTokenAccount: null, // No treasury account for this test
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([user, attester])
      .rpc();
    
    // Verify mint
    const tokenVaultState = await program.account.tokenVaultState.fetch(tokenVaultStatePda);
    expect(tokenVaultState.totalSupply.toNumber()).to.be.greaterThan(0);
    expect(tokenVaultState.totalUnderlyingAssets.toNumber()).to.equal(1_000_000);
    
    // Check user balance
    const tokenAccountInfo = await provider.connection.getTokenAccountBalance(userTokenAccount);
    expect(Number(tokenAccountInfo.value.amount)).to.be.greaterThan(0);
    
    console.log(`✓ Minted tokens: ${tokenVaultState.totalSupply.toString()}, NAV: ${tokenVaultState.navPerToken.toString()}`);
  });

  it("Accrues yield over time", async () => {
    // Wait a bit and accrue yield
    await new Promise(resolve => setTimeout(resolve, 2000));
    
    await program.methods
      .accrueYield()
      .accounts({
        admin: admin.publicKey,
        globalConfig: globalConfigPda,
        tokenVaultState: tokenVaultStatePda,
        mint: mint.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    
    const tokenVaultState = await program.account.tokenVaultState.fetch(tokenVaultStatePda);
    // NAV should have increased slightly due to yield accrual
    expect(tokenVaultState.navPerToken.toNumber()).to.be.greaterThan(1_000_000_000);
    
    console.log(`✓ Yield accrued, new NAV: ${tokenVaultState.navPerToken.toString()}`);
  });

  it("Redeems tokens for underlying assets", async () => {
    // Get current token balance
    const tokenAccountInfo = await provider.connection.getTokenAccountBalance(userTokenAccount);
    const tokenBalance = new anchor.BN(tokenAccountInfo.value.amount);
    
    // Redeem half of the tokens
    const redeemAmount = tokenBalance.div(new anchor.BN(2));
    
    const tokenVaultStateBefore = await program.account.tokenVaultState.fetch(tokenVaultStatePda);
    
    await program.methods
      .redeem(redeemAmount)
      .accounts({
        user: user.publicKey,
        attester: attester.publicKey,
        globalConfig: globalConfigPda,
        tokenVaultState: tokenVaultStatePda,
        mint: mint.publicKey,
        userTokenAccount: userTokenAccount,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([user, attester])
      .rpc();
    
    // Verify redemption
    const tokenVaultStateAfter = await program.account.tokenVaultState.fetch(tokenVaultStatePda);
    expect(tokenVaultStateAfter.totalSupply.toNumber()).to.be.lessThan(
      tokenVaultStateBefore.totalSupply.toNumber()
    );
    
    console.log(`✓ Redeemed tokens, new supply: ${tokenVaultStateAfter.totalSupply.toString()}`);
  });

  it("Pauses and unpauses the protocol", async () => {
    // Pause
    await program.methods
      .pause(true)
      .accounts({
        admin: admin.publicKey,
        globalConfig: globalConfigPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    
    let globalConfig = await program.account.globalConfig.fetch(globalConfigPda);
    expect(globalConfig.paused).to.be.true;
    
    // Try to mint (should fail)
    try {
      await program.methods
        .mint(new anchor.BN(1000))
        .accounts({
          user: user.publicKey,
          attester: attester.publicKey,
          globalConfig: globalConfigPda,
          tokenVaultState: tokenVaultStatePda,
          mint: mint.publicKey,
          userTokenAccount: userTokenAccount,
          treasuryTokenAccount: null,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .signers([user, attester])
        .rpc();
      
      expect.fail("Should have failed when paused");
    } catch (err) {
      expect(err.toString()).to.include("ProgramPaused");
    }
    
    // Unpause
    await program.methods
      .pause(false)
      .accounts({
        admin: admin.publicKey,
        globalConfig: globalConfigPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    
    globalConfig = await program.account.globalConfig.fetch(globalConfigPda);
    expect(globalConfig.paused).to.be.false;
    
    console.log("✓ Pause/unpause works correctly");
  });

  it("Manages compliance whitelist", async () => {
    const testAccount = Keypair.generate();
    
    // Add to whitelist
    const [whitelistPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("account_list"), Buffer.from("whitelist")],
      program.programId
    );
    
    await program.methods
      .addToList(true) // whitelist
      .accounts({
        admin: admin.publicKey,
        globalConfig: globalConfigPda,
        complianceState: complianceStatePda,
        accountList: whitelistPda,
        accountToAdd: testAccount.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    
    // Enable compliance
    await program.methods
      .updateCompliance(true, true) // enabled, whitelist mode
      .accounts({
        admin: admin.publicKey,
        globalConfig: globalConfigPda,
        complianceState: complianceStatePda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    
    const complianceState = await program.account.complianceState.fetch(complianceStatePda);
    expect(complianceState.enabled).to.be.true;
    expect(complianceState.whitelistMode).to.be.true;
    
    console.log("✓ Compliance whitelist management works");
  });
});
