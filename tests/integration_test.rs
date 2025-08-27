use mollusk_svm::{program::keyed_account_for_system_program, Mollusk};
use solana_account::Account;
use solana_instruction::{AccountMeta, Instruction};
use solana_pubkey::Pubkey;

const ID: Pubkey = solana_pubkey::pubkey!("22222222222222222222222222222222222222222222");
#[test]
fn test_deposit() {
    std::env::set_var("SBF_OUT_DIR", "../target/deploy");  

    let program_id = Pubkey::from([
        0x0f, 0x1e, 0x6b, 0x14, 0x21, 0xc0, 0x4a, 0x07,
        0x04, 0x31, 0x26, 0x5c, 0x19, 0xc5, 0xbb, 0xee,
        0x19, 0x92, 0xba, 0xe8, 0xaf, 0xd1, 0xcd, 0x07,
        0x8e, 0xf8, 0xaf, 0x70, 0x47, 0xdc, 0x11, 0xf7,
    ]);
    // Verify that both formats of the program ID are equal
    assert_eq!(ID, program_id);

    let mut mollusk = Mollusk::default();
    mollusk.add_program(&ID, 
            "blueshift_vault", 
            &solana_pubkey::pubkey!("BPFLoaderUpgradeab1e11111111111111111111111"));
    
    // Create test accounts
    let owner = Pubkey::new_unique();
    let (vault, _bump) = Pubkey::find_program_address(&[b"vault", owner.as_ref()], &ID);
    let empty: Pubkey = Pubkey::default();
    
    // Create instruction data for deposit
    let mut instruction_data = vec![0u8]; // Deposit discriminator
    instruction_data.extend_from_slice(&1000u64.to_le_bytes()); // Amount
    
    let instruction = Instruction {
        program_id: ID,
        accounts: vec![
            AccountMeta::new(owner, true),
            AccountMeta::new(vault, false),
            AccountMeta::new(empty, false),
        ],
        data: instruction_data,
    };
    
    // Execute the instruction
    let result = mollusk.process_instruction(&instruction, &[
        (owner, Account::new(1_000_000_000, 0, &solana_system_program::id())),
        (vault, Account::new(0, 0, &solana_system_program::id())),
        keyed_account_for_system_program()
    ]);
    
    

    // Assert the instruction succeeded
    assert!(matches!(result.program_result, mollusk_svm::result::ProgramResult::Success));

    // retrieve account and assert that the vault account has the correct amount of lamports
    let vault_account = result.get_account(&vault).unwrap();
    assert_eq!(vault_account.lamports, 1000);
}

#[test]
fn test_withdraw() {
    std::env::set_var("SBF_OUT_DIR", "../target/deploy");

    let program_id = Pubkey::from([
        0x0f, 0x1e, 0x6b, 0x14, 0x21, 0xc0, 0x4a, 0x07,
        0x04, 0x31, 0x26, 0x5c, 0x19, 0xc5, 0xbb, 0xee,
        0x19, 0x92, 0xba, 0xe8, 0xaf, 0xd1, 0xcd, 0x07,
        0x8e, 0xf8, 0xaf, 0x70, 0x47, 0xdc, 0x11, 0xf7,
    ]);
    let mollusk = Mollusk::new(&program_id, "blueshift_vault");
    
    // Create test accounts
    let owner = Pubkey::new_unique();
    let (vault, _bump) = Pubkey::find_program_address(&[b"vault", owner.as_ref()], &ID);
    let empty: Pubkey = Pubkey::default();
    
    // Create instruction data for withdraw
    let instruction_data = vec![1u8]; // Withdraw discriminator
    
    let instruction = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(owner, true),
            AccountMeta::new(vault, false),
            AccountMeta::new(empty, false),
        ],
        data: instruction_data,
    };
    
    // Execute the instruction
    let result = mollusk.process_instruction(&instruction, &[
        (owner, Account::new(1_000_000_000, 0, &solana_system_program::id())),
        (vault, Account::new(1_000_000_000, 0, &solana_system_program::id())),
        keyed_account_for_system_program()
    ]);
    
    // Assert the instruction succeeded
    assert!(matches!(result.program_result, mollusk_svm::result::ProgramResult::Success));
    
    // Retrieve account and assert that the owner account has the correct amount of lamports
    let owner_account = result.get_account(&owner).unwrap();
    assert_eq!(owner_account.lamports, 2_000_000_000);
}