//! Error types for DOH proxy

use thiserror::Error;

#[derive(Error, Debug)]
pub enum DohProxyError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("TLS error: {0}")]
    Tls(#[from] rustls::Error),

    #[error("DNS error: {0}")]
    Dns(String),

    #[error("ECH config not found for domain: {0}")]
    EchConfigNotFound(String),

    #[error("ECH not supported by server: {0}")]
    EchNotSupported(String),

    #[error("Invalid URL: {0}")]
    InvalidUrl(String),

    #[error("Connection timeout")]
    Timeout,

    #[error("Proxy error: {0}")]
    Proxy(String),

    #[error("Parse error: {0}")]
    Parse(String),

    #[error("Certificate error: {0}")]
    Certificate(String),

    /// ECH 被拒且服务端给了 retry_configs：换钥匙重试
    #[error(
        "ECH rejected by {}, retry_configs available ({} bytes)",
        addr.map(|a| a.to_string()).unwrap_or_else(|| "upstream proxy".to_string()),
        configs.len()
    )]
    EchRetry {
        addr: Option<std::net::SocketAddr>,
        configs: Vec<u8>,
    },

    /// 指定地址 TCP 就连不上（拒绝 / 超时），可以算到这个地址头上
    #[error("TCP connect to {addr} failed: {reason}")]
    Unreachable {
        addr: std::net::SocketAddr,
        reason: String,
    },
}

pub type Result<T> = std::result::Result<T, DohProxyError>;
