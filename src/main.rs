//use std::sync::mpsc;                  // multiple producer, single consumer
//use std::thread;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<i32>(2); // tx = sender, rx = receiver

    let producer = tokio::spawn(async move {
        for i in 1..=6 {
            if tx.send(i).await.is_err() {
                eprintln!("receiver dropped before sending {i}");
                break;
            }
            println!("sent {i}");
        }
    });

    let consumer = tokio::spawn(async move {
        while let Some(i) = rx.recv().await {
            sleep(Duration::from_millis(100 as u64)).await;
            println!("got {i}");
        }
    });

    let _ = tokio::join!(producer, consumer);
}
