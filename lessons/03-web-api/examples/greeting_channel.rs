//! 不启动 HTTP 服务，先用一个只能传一次值的通道观察 `.await`。
//!
//! 运行 `cargo run --example greeting_channel`。为什么先调用了 `greet`，
//! 却先看到“准备完毕”？为什么只用一个线程也能等到消息？

use tokio::sync::oneshot::{self, error::RecvError};

async fn greet(receiver: oneshot::Receiver<String>) -> Result<String, RecvError> {
    println!("等待名字");
    let name = receiver.await?;
    Ok(format!("Hello, {name}!"))
}

async fn exchange(name: String) -> Result<String, RecvError> {
    let (sender, receiver) = oneshot::channel();
    let response = greet(receiver);
    let delivery = async {
        println!("发送名字");
        if let Err(unsent) = sender.send(name) {
            eprintln!("接收端已关闭，未送达：{unsent}");
        }
    };

    println!("准备完毕");
    // 如果先单独等待 response 完成，delivery 就永远没机会发送名字。
    let (message, ()) = tokio::join!(response, delivery);
    message
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), RecvError> {
    println!("{}", exchange(String::from("Rust")).await?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn delivers_the_name_on_one_thread() {
        let message = exchange(String::from("小林")).await.unwrap();
        assert_eq!(message, "Hello, 小林!");
    }

    #[tokio::test]
    async fn closed_sender_is_an_error_not_an_empty_name() {
        let (sender, receiver) = oneshot::channel();
        drop(sender);
        assert!(greet(receiver).await.is_err());
    }
}
