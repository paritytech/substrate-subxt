//! Run the chain head driver in a task and print finalized blocks from a local node.
use std::sync::Arc;
use subxt::backend::ChainHeadBackend;
use subxt::ext::futures::StreamExt;
use subxt::rpcs::RpcClient;
use subxt::{OnlineClient, PolkadotConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rpc = RpcClient::from_insecure_url("ws://127.0.0.1:9944").await?;
    let (backend, mut driver) = ChainHeadBackend::<PolkadotConfig>::builder().build(rpc);

    // The client needs the driver to make progress even while it is connecting.
    let driver_task = tokio::spawn(async move {
        while let Some(result) = driver.next().await {
            if let Err(error) = result {
                // Returning here would skip the poll that tells subscribers the driver stopped.
                eprintln!("Chain head error: {error}");
            }
        }
    });

    let client = OnlineClient::from_backend(Arc::new(backend)).await?;
    let mut blocks = client.stream_blocks().await?;
    while let Some(block) = blocks.next().await {
        match block {
            Ok(block) => println!("Finalized block {}", block.number()),
            Err(error) => eprintln!("Block stream error: {error}"),
        }
    }

    driver_task.await?;
    Ok(())
}
