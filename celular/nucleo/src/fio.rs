//! O jeito de falar pelo fio: um pedido por canal. Um cabecalho JSON com o tamanho na frente e, depois dele, o corpo.
use iroh::endpoint::{RecvStream, SendStream};
use serde_json::Value;

/// O nome da conversa. Muda se um dia o jeito de falar mudar.
pub const ALPN: &[u8] = b"tsuzuku/celular/1";
/// O maior cabecalho aceito de quem ainda nao entrou, e de quem ja entrou.
pub const MAX_FORA: usize = 2 << 10;
pub const MAX_PEDIDO: usize = 32 << 10;

/// Por que o PC fechou a conversa.
pub const NAO_PODE: u32 = 1;
pub const DESLIGOU: u32 = 3;

pub async fn manda(s: &mut SendStream, v: &Value) -> Result<(), String> {
    let b = v.to_string().into_bytes();
    s.write_all(&(b.len() as u32).to_be_bytes()).await.map_err(|e| e.to_string())?;
    s.write_all(&b).await.map_err(|e| e.to_string())
}

/// Le um cabecalho. O tamanho e conferido antes de reservar memoria.
pub async fn recebe(r: &mut RecvStream, max: usize) -> Result<Value, String> {
    let mut n = [0u8; 4];
    r.read_exact(&mut n).await.map_err(|e| e.to_string())?;
    let n = u32::from_be_bytes(n) as usize;
    if n > max {
        return Err("pedido grande demais".into());
    }
    let mut b = vec![0u8; n];
    r.read_exact(&mut b).await.map_err(|e| e.to_string())?;
    serde_json::from_slice(&b).map_err(|e| e.to_string())
}
