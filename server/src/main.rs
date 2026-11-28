mod connection;
mod matchmaker;
mod session;

use crate::connection::handle_connection;
use crate::matchmaker::MatchmakerHandle;
use anyhow::Result;
use std::time::Duration;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    let matchmaker = MatchmakerHandle::new();
    let listener = TcpListener::bind("0.0.0.0:8080").await?;
    println!("Listening on port 8080...");

    loop {
        let (stream, addr) = match listener.accept().await {
            Ok(accepted) => accepted,
            Err(e) => {
                // e.g. out of file descriptors. keep serving existing games
                eprintln!("accept failed: {e}");
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
        };

        let matchmaker = matchmaker.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_connection(stream, matchmaker).await {
                eprintln!("connection {addr} ended: {e:#}");
            }
        });
    }
}
