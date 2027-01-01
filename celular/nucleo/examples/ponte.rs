use iroh::{endpoint::{presets, QuicTransportConfig}, Endpoint, EndpointAddr, TransportAddr};
use std::time::{Duration, Instant};
#[tokio::main]
async fn main() {
    for volta in 0..3 {
        let t = || QuicTransportConfig::builder().keep_alive_interval(Duration::from_secs(10)).build();
        let s = Endpoint::builder(presets::N0).clear_ip_transports().alpns(vec![b"x".to_vec()]).transport_config(t()).bind().await.unwrap();
        s.online().await;
        let a = s.addr();
        println!("PONTE volta {volta} rele {:?}", a.relay_urls().next());
        let e = s.clone();
        tokio::spawn(async move {
            let c = e.accept().await.unwrap().await.unwrap();
            let (mut w, _r) = c.accept_bi().await.unwrap();
            let b = vec![7u8; 64 << 10];
            while w.write_all(&b).await.is_ok() {}
        });
        let c = Endpoint::builder(presets::N0).clear_ip_transports().transport_config(t()).bind().await.unwrap();
        let alvo = EndpointAddr::from_parts(a.id, a.relay_urls().map(|r| TransportAddr::Relay(r.clone())));
        let i = Instant::now();
        let k = c.connect(alvo, b"x").await.unwrap();
        println!("PONTE ligou em {:?}", i.elapsed());
        let (mut w, mut r) = k.open_bi().await.unwrap();
        w.write_all(b"oi").await.unwrap();
        let (i, mut n, mut marca, mut ult) = (Instant::now(), 0usize, 5, 0usize);
        let mut b = vec![0u8; 64 << 10];
        while i.elapsed().as_secs() < 60 {
            if let Ok(Ok(Some(x))) = tokio::time::timeout(Duration::from_secs(1), r.read(&mut b)).await { n += x }
            if i.elapsed().as_secs() >= marca { println!("PONTE {marca:>2}s total {:.2} MB, agora {:.2} Mbps", n as f64 / 1e6, (n - ult) as f64 * 8.0 / 5e6); ult = n; marca += 5; }
        }
        k.close(0u32.into(), b""); c.close().await; s.close().await;
    }
}
