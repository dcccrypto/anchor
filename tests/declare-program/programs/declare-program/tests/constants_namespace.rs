use anchor_lang::prelude::*;

declare_program!(constants_namespace);
use constants_namespace::{
    constants::{ADMINS, ADMIN_GROUPS, BACKUP_ADMIN, CONFIG, SEEDS},
    types::Mode,
};

#[test]
fn defined_constant_values_resolve_through_defined_namespace() {
    assert!(matches!(CONFIG.mode, Mode::Ready));
}

#[test]
fn pubkeys_and_bytes_nested_in_constant_values_are_parsed() {
    let token = pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
    let admin = pubkey!("4Nd1mBQtrMJVYVfKf2PJy9NZUZdTAsp7D4xWLs4gDB4T");
    assert_eq!(ADMINS, [token, admin]);
    assert_eq!(ADMIN_GROUPS, [[token]]);
    assert_eq!(BACKUP_ADMIN, Some(admin));
    assert_eq!(SEEDS, [b"a".as_slice(), b"bc"]);
}
