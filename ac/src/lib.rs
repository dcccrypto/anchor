#![allow(dead_code, unexpected_cfgs)]
use anchor_lang::prelude::*;
declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

// Builds on both sides.
#[constant] pub const S: &str = "a \"quoted\" str";
#[constant] const PRIVATE: u8 = 7;
#[constant] pub const BYTES: &[u8] = b"test";
#[constant] pub const ARR: [u8; 3] = [1, 2, 3];
#[constant] pub const ARRU64: [u64; 2] = [1, 2];
#[constant] pub const PK: Pubkey = pubkey!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");
#[constant] pub const NEG: i8 = -5;
#[constant] pub const SUM: u64 = 8 + 32 * 2;
#[constant] pub const BOOL: bool = true;
#[constant] pub const F32: f32 = 0.1;
#[constant] pub const F32B: f32 = 0.123456789;
#[constant] pub const F64: f64 = 0.1;
#[constant] pub const CH: u8 = b't';
#[constant] pub const U128S: u128 = 1_000;
#[constant] pub const REF: u64 = SUM * 2;
#[constant] pub const lower: u8 = 3;
/// docs here
#[constant] pub const DOC: u16 = 1;
pub mod one { use super::*; #[constant] pub const SAME: u8 = 1; #[constant] pub(super) const VIS: u8 = 9; }
pub mod two { use super::*; #[constant] pub const SAME: u8 = 2; mod inner { use super::*; #[constant] const DEEP: u8 = 4; } }
#[cfg(feature = "on")] #[constant] pub const CFG_A: u8 = 1;
#[constant] #[cfg(feature = "on")] pub const CFG_B: u8 = 1;
#[cfg(feature = "on")] #[constant] pub const EITHER: u8 = 1;
#[cfg(not(feature = "on"))] #[constant] pub const EITHER: u8 = 2;

// One by one: what breaks on main and what may break on the branch.
#[cfg(feature = "c1")] #[constant] pub const BIG: u64 = 1_000_000_000_000;
#[cfg(feature = "c2")] #[constant] pub const NOT0: u64 = !0;
#[cfg(feature = "c3")] #[constant] pub const YEARS: i64 = 60 * 60 * 24 * 365 * 100;
#[cfg(feature = "c4")] #[constant] pub const OPT: Option<u8> = None;
#[cfg(feature = "c5")] #[constant] pub const SEEDS: &[&[u8]] = &[b"a", b"bc"];
#[cfg(feature = "c6")] #[constant] pub const SHIFT: u128 = 1 << 100;
#[cfg(feature = "c7")] #[constant] pub const _: u8 = 1;
#[cfg(feature = "c8")] #[constant] #[deprecated] pub const OLD: u8 = 1;
