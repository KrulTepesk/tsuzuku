//! O app do celular sem o celular: abre a mesma tela num navegador do PC. So para testar.
use tsuzuku_cel::cliente::{Cel, Config};
#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::path::PathBuf::from(a.get(1).cloned().unwrap_or("/tmp/cel".into()));
    let _ = std::fs::create_dir_all(&d);
    let k = d.join("chave");
    if !k.exists() { std::fs::write(&k, tsuzuku_cel::iroh::SecretKey::generate().to_bytes()).unwrap(); }
    let c = Cel::novo(Config { pasta: d.clone(), cache: d.join("cache"), chave: std::fs::read(&k).unwrap().try_into().unwrap(), versao: "teste".into() });
    println!("{}", tsuzuku_cel::abre(c.clone(), a.get(2).and_then(|x| x.parse().ok()).unwrap_or(0)).await.unwrap());
    std::future::pending::<()>().await;
}
