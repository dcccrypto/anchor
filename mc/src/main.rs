use {mollusk_svm::{sysvar::Sysvars, Mollusk}, solana_account::Account, solana_pubkey::Pubkey, solana_rent::Rent, solana_system_interface::instruction::transfer};
fn sys(l: u64) -> Account { Account::new(l, 0, &solana_sdk_ids::system_program::id()) }
fn rent_acc(r: Rent) -> (Pubkey, Account) { Sysvars { rent: r, ..Default::default() }.keyed_account_for_rent_sysvar() }
fn run(label: &str, m: &Mollusk, amount: u64, extra: Vec<(Pubkey, Account)>) {
    let (a, b) = (Pubkey::new_unique(), Pubkey::new_unique());
    let ix = transfer(&a, &b, amount);
    let mut accs = vec![(a, sys(100_000_000)), (b, Account::default())]; accs.extend(extra);
    let one = m.process_instruction(&ix, &accs).program_result;
    let chain = m.process_instruction_chain(&[ix.clone(), ix.clone()], &accs).program_result;
    let tx = m.process_transaction_instructions(&[ix.clone()], &accs, None).program_result;
    println!("{label}: one={one:?} chain={chain:?} tx={tx:?}");
}
fn main() {
    let mut m = Mollusk::default(); m.config.panic = false; m.config.verbose = false;
    let full = Rent::default().minimum_balance(0); let mine = m.rent().minimum_balance(0);
    println!("Rent::default() min(0)={full} mollusk min(0)={mine}");
    let low = Rent::with_lamports_per_byte(1_000); let high = Rent::with_lamports_per_byte(20_000);
    let lowmin = low.minimum_balance(0);
    run("no rent account, enough", &m, mine, vec![]);
    run("no rent account, too little", &m, lowmin, vec![]);
    run("same rent account, enough", &m, mine, vec![m.sysvars().keyed_account_for_rent_sysvar()]);
    run("low rent account, low amount", &m, lowmin, vec![rent_acc(low.clone())]);
    run("high rent account, default amount", &m, mine, vec![rent_acc(high.clone())]);
    let id = solana_sdk_ids::sysvar::rent::id();
    run("empty rent account, enough", &m, mine, vec![(id, Account::default())]);
    run("empty rent account, too little", &m, lowmin, vec![(id, Account::default())]);
    run("3-byte rent account, enough", &m, mine, vec![(id, Account { data: vec![1, 2, 3], ..Default::default() })]);
    let mut old = 3480u64.to_le_bytes().to_vec(); old.extend(2.0f64.to_le_bytes()); old.push(50);
    run("old layout 3480 x 2.0, enough", &m, mine, vec![(id, Account { data: old.clone(), ..Default::default() })]);
    run("old layout 3480 x 2.0, half", &m, mine / 2 + 1, vec![(id, Account { data: old, ..Default::default() })]);
    let mut m2 = Mollusk::default(); m2.config.panic = false; m2.config.verbose = false; m2.sysvars_mut().rent = low.clone();
    run("sysvars low, no account, low amount", &m2, lowmin, vec![]);
    run("sysvars low, account default, low amount", &m2, lowmin, vec![rent_acc(Rent::with_lamports_per_byte(6960))]);
    std::panic::set_hook(Box::new(|i| println!("   (panic: {i})")));
    for (n, data) in [("all 0xff", vec![0xffu8; 17]), ("huge lamports x 1.0", { let mut d = u64::MAX.to_le_bytes().to_vec(); d.extend(1.0f64.to_le_bytes()); d.push(50); d }), ("NaN threshold", { let mut d = 3480u64.to_le_bytes().to_vec(); d.extend(f64::NAN.to_le_bytes()); d.push(50); d })] {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(n, &m, mine, vec![(id, Account { data, ..Default::default() })])));
        println!("rent account {n}: harness {}", if r.is_ok() { "returned" } else { "PANICKED" });
    }
    // context: the store keeps the Rent account of the first call, then the user changes the sysvar
    use std::collections::HashMap;
    let (a, b) = (Pubkey::new_unique(), Pubkey::new_unique());
    let mut store = HashMap::new(); store.insert(a, sys(100_000_000));
    let mut m3 = Mollusk::default(); m3.config.panic = false; m3.config.verbose = false;
    let mut ctx = m3.with_context(store);
    let mut ix = transfer(&a, &b, mine); ix.accounts.push(solana_system_interface::instruction::transfer(&id, &id, 0).accounts[1].clone());
    ix.accounts.last_mut().unwrap().is_writable = false;
    println!("context first call: {:?}", ctx.process_instruction(&ix).program_result);
    ctx.mollusk.sysvars_mut().rent = low.clone();
    let c = Pubkey::new_unique(); let mut ix2 = transfer(&a, &c, lowmin); ix2.accounts.push(ix.accounts[2].clone());
    println!("context, sysvar lowered later, rent account named in the instruction: {:?}", ctx.process_instruction(&ix2).program_result);
    let ix3 = transfer(&a, &Pubkey::new_unique(), lowmin);
    println!("context, sysvar lowered later, not named: {:?}", ctx.process_instruction(&ix3).program_result);
    // speed
    let ix = transfer(&a, &a, 0); let accs = vec![(a, sys(100_000_000))];
    for _ in 0..3 { let t = std::time::Instant::now(); for _ in 0..20_000 { std::hint::black_box(m.process_instruction(&ix, &accs)); } println!("speed: {} ns/ix", t.elapsed().as_nanos() / 20_000); }
}
