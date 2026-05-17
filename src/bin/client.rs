use futures_util::sink::SinkExt;
use futures_util::stream::StreamExt;
use http::Uri;
use std::error::Error;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_websockets::{ClientBuilder, Message};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let uri = Uri::from_static("ws://127.0.0.1:2000");
    let (mut ws_stream, _) = ClientBuilder::from_uri(uri).connect().await?;

    println!("Haekal Alexander Dinova client connected to ws://127.0.0.1:2000");
    println!("Type a message and press Enter to broadcast it.");

    let stdin = tokio::io::stdin();
    let mut stdin = BufReader::new(stdin).lines();

    loop {
        tokio::select! {
            line = stdin.next_line() => {
                match line? {
                    Some(text) => {
                        if !text.trim().is_empty() {
                            ws_stream.send(Message::text(text)).await?;
                        }
                    }
                    None => break,
                }
            }
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(message)) => {
                        if let Some(text) = message.as_text() {
                            println!("Broadcast received: {text}");
                        }
                    }
                    Some(Err(err)) => return Err(Box::new(err) as Box<dyn Error + Send + Sync>),
                    None => break,
                }
            }
        }
    }

    Ok(())
}
