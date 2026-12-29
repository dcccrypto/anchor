// Own check: the generated fetch functions against a small server that writes down each request.
use {solana_rpc_client::rpc_client::RpcClient, solana_address::Address, std::{io::{Read, Write}, net::TcpListener, sync::{Arc, Mutex}}};
use sys::{accounts::*, shared::MaybeAccount};
fn serve(reply: fn(&str) -> (u16, String)) -> (String, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap(); let url = format!("http://{}", l.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(vec![])); let s2 = seen.clone();
    std::thread::spawn(move || for c in l.incoming() { let mut c = c.unwrap(); let mut buf = vec![]; let mut t = [0u8; 4096];
        loop { let n = c.read(&mut t).unwrap(); if n == 0 { break } buf.extend(&t[..n]); let s = String::from_utf8_lossy(&buf).to_string();
            if let Some(h) = s.find("\r\n\r\n") { let len: usize = s[..h].lines().find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap())).unwrap_or(0); if buf.len() >= h + 4 + len { let body = s[h + 4..].to_string(); s2.lock().unwrap().push(body.clone()); let (code, b) = reply(&body); write!(c, "HTTP/1.1 {code} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{b}", b.len()).unwrap(); break } } } });
    (url, seen)
}
fn value(body: &str, v: &str) -> String { let v = if body.contains("getMultipleAccounts") { format!("[{v}]") } else { v.to_string() }; format!(r#"{{"jsonrpc":"2.0","id":0,"result":{{"context":{{"slot":1,"apiVersion":"3.0.0"}},"value":{v}}}}}"#) }
fn acc(data: &str) -> String { format!(r#"{{"lamports":5,"data":["{data}","base64"],"owner":"11111111111111111111111111111111","executable":false,"rentEpoch":0,"space":80}}"#) }
fn main() {
    let ok: fn(&str) -> (u16, String) = |b| (200, value(b, &acc("AQAAAAEAAAABAgMEBQYHCAkKCwwNDg8QERITFBUWFxgZGhscHR4fIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAiBMAAAAAAAA=")));
    let missing: fn(&str) -> (u16, String) = |b| (200, value(b, "null"));
    let broken: fn(&str) -> (u16, String) = |b| (200, value(b, &acc("AQ==")));
    let rpcerr: fn(&str) -> (u16, String) = |_| (200, r#"{"jsonrpc":"2.0","id":0,"error":{"code":-32005,"message":"Node is behind by 42 slots"}}"#.into());
    let http: fn(&str) -> (u16, String) = |_| (403, "no".into());
    let a = Address::from([7u8; 32]);
    for (n, f) in [("exists", ok), ("missing", missing), ("broken data", broken), ("rpc error", rpcerr), ("http 403", http)] {
        for c in [solana_commitment_config::CommitmentConfig::processed(), solana_commitment_config::CommitmentConfig::finalized()] {
            let (url, seen) = serve(f); let rpc = RpcClient::new_with_commitment(url, c);
            let one = match fetch_nonce(&rpc, &a) { Ok(x) => format!("Ok lamports={} addr={} fee={} owner={}", x.account.lamports, x.address == a, x.data.lamports_per_signature, x.account.owner), Err(e) => format!("Err {:?} {e}", e.kind()) };
            let may = match fetch_maybe_nonce(&rpc, &a) { Ok(MaybeAccount::Exists(x)) => format!("Exists lamports={} fee={}", x.account.lamports, x.data.lamports_per_signature), Ok(MaybeAccount::NotFound(x)) => format!("NotFound same={}", x == a), Err(e) => format!("Err {:?} {e}", e.kind()) };
            println!("{n} | fetch: {one}\n{n} | maybe: {may}\n{n} | asked: {}", seen.lock().unwrap().first().map(|s| s.replace(&a.to_string(), "ADDR")).unwrap_or_default());
        }
    }
}
