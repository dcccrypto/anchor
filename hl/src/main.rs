// Own check: a small JSON-RPC server and the public API of `helius`.
use helius::types::{CreateSmartTransactionSeedConfig, TransactionVersion};
use helius::Helius;
use solana_sdk::signature::{keypair_from_seed, Keypair, Signer};
use solana_system_interface::instruction::transfer;
use std::io::{Read, Write};
use std::sync::Arc;

fn serve(sim: &'static str) -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    std::thread::spawn(move || {
        for s in l.incoming() {
            let mut s = s.unwrap();
            std::thread::spawn(move || {
                let mut b = Vec::new();
                let mut t = [0u8; 8192];
                loop {
                    let n = s.read(&mut t).unwrap_or(0);
                    if n == 0 { return; }
                    b.extend_from_slice(&t[..n]);
                    let x = String::from_utf8_lossy(&b).to_string();
                    let Some(h) = x.find("\r\n\r\n") else { continue };
                    let len: usize = x[..h].lines().find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap())).unwrap_or(0);
                    if b.len() >= h + 4 + len { break; }
                }
                let x = String::from_utf8_lossy(&b).to_string();
                let r = if x.contains("getLatestBlockhash") {
                    r#"{"context":{"slot":1},"value":{"blockhash":"EkSnNWid2cvwEVnVx9aBqawnmiCNiDgp3gUdkDPTKN1N","lastValidBlockHeight":200}}"#
                } else if x.contains("getPriorityFeeEstimate") { r#"{"priorityFeeEstimate":1000.0}"# } else { sim };
                let id = if x.contains("getPriorityFeeEstimate") { "\"1\"" } else { "0" };
                let body = format!(r#"{{"jsonrpc":"2.0","result":{r},"id":{id}}}"#);
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            });
        }
    });
    url
}

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let sims = [
        ("works, 50000 units", r#"{"context":{"slot":1},"value":{"err":null,"logs":[],"accounts":null,"unitsConsumed":50000,"returnData":null}}"#),
        ("program error, 300 units", r#"{"context":{"slot":1},"value":{"err":{"InstructionError":[1,{"Custom":1}]},"logs":[],"accounts":null,"unitsConsumed":300,"returnData":null}}"#),
        ("BlockhashNotFound, 0 units", r#"{"context":{"slot":1},"value":{"err":"BlockhashNotFound","logs":[],"accounts":null,"unitsConsumed":0,"returnData":null}}"#),
    ];
    for (name, sim) in sims {
        for v in [TransactionVersion::Auto, TransactionVersion::V1] {
            let tag = if matches!(v, TransactionVersion::V1) { "v1" } else { "auto" };
            let h = Helius::new_with_url(&serve(sim)).unwrap();
            let seed = [7u8; 32];
            let kp: Keypair = keypair_from_seed(&seed).unwrap();
            let ix = vec![transfer(&kp.pubkey(), &solana_sdk::pubkey::Pubkey::new_unique(), 1)];
            let arc: Vec<Arc<dyn Signer>> = vec![Arc::new(keypair_from_seed(&seed).unwrap())];
            let short = |r: String| r.chars().take(110).collect::<String>();
            println!("OWN {name} | {tag} | get_compute_units | {}", short(format!("{:?}", h.get_compute_units(ix.clone(), kp.pubkey(), vec![], Some(&arc), v).await)));
            println!("OWN {name} | {tag} | thread_safe | {}", short(format!("{:?}", h.get_compute_units_thread_safe(ix.clone(), kp.pubkey(), vec![], Some(&[&kp]), v).await)));
            let c = CreateSmartTransactionSeedConfig { instructions: ix, signer_seeds: vec![seed], version: v, ..Default::default() };
            println!("OWN {name} | {tag} | with_seeds | {}", match h.create_smart_transaction_with_seeds(&c).await { Ok(_) => "Ok, transaction built".into(), Err(e) => short(format!("Err {e:?}")) });
        }
    }
}
