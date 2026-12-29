
// Own check, not theirs: both programs, both token programs, and one mint for everything.
#[test_matrix([AtaProgram::Legacy, AtaProgram::Pinocchio], [spl_token_interface::id(), spl_token_2022_interface::id()], [false, true])]
fn own_wallet_is_nested_mint(program: AtaProgram, tp: Address, same_mint: bool) {
    let mut harness = AtaTestHarness::new_with_ata_program(&tp, program);
    let (nested_mint, auth) = harness.create_mint_with_token_program(tp, 0);
    let wallet = nested_mint;
    let owner_mint = if same_mint { nested_mint } else { harness.create_mint_with_token_program(tp, 0).0 };
    let owner_ata = harness.create_ata_for_owner_with_token_program(wallet, 1_000_000, owner_mint, tp);
    let nested_ata = harness.create_ata_for_owner_with_token_program(owner_ata, 1_000_000, nested_mint, tp);
    harness.mint_tokens_to_with_token_program(nested_mint, auth, nested_ata, tp, TEST_MINT_AMOUNT);
    let destination_ata = if same_mint { owner_ata } else { harness.create_ata_for_owner_with_token_program(wallet, 1_000_000, nested_mint, tp) };
    let ix = build_recover_nested_instruction(&wallet, &owner_mint, &nested_mint, &tp, &tp, &[]);
    assert_recover_nested_success(RecoverNestedSetup { harness, wallet, owner_ata, owner_mint, nested_mint, nested_ata, destination_ata }, ix);
}
