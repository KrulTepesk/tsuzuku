//! O que o Tsuzuku do celular e o do PC tem em comum (`fio`) e o lado do celular (`cliente`).
pub mod fio;
pub use iroh;
#[cfg(feature = "cliente")]
pub mod cliente;
#[cfg(feature = "cliente")]
mod http;
#[cfg(target_os = "android")]
mod android;

#[cfg(feature = "cliente")]
pub async fn abre(c: std::sync::Arc<cliente::Cel>, porta: u16) -> Result<String, String> {
    http::limpa(&c, 120 << 20);
    http::atende(c, porta).await
}
