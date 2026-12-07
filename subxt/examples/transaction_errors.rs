//! Inspect a failed balance transfer on a local development node with a funded Alice account.
use subxt::error::{
    DispatchError, TokenError, TransactionEventsError, TransactionFinalizedSuccessError,
};
use subxt::{Error, OnlineClient, PolkadotConfig};
use subxt_signer::sr25519::dev;

#[subxt::subxt(runtime_metadata_path = "../artifacts/polkadot_metadata_small.scale")]
mod polkadot {}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let client = OnlineClient::<PolkadotConfig>::new().await?;
    let at_block = client.at_current_block().await?;

    // Alice can pay the fee, but the transfer amount exceeds her balance.
    let dest = dev::bob().public_key().into();
    let transfer = polkadot::transactions()
        .balances()
        .transfer_allow_death(dest, u128::MAX / 2);
    let progress = at_block
        .transactions()
        .sign_and_submit_then_watch_default(&transfer, &dev::alice())
        .await?;

    let dispatch_error = match progress.wait_for_finalized_success().await {
        Ok(_) => {
            println!("Transfer succeeded");
            return Ok(());
        }
        Err(TransactionFinalizedSuccessError::SuccessError(
            TransactionEventsError::ExtrinsicFailed(error),
        )) => error,
        Err(error) => return Err(error.into()),
    };

    // The runtime can report insufficient funds as a token error or a balances
    // pallet error. Only the pallet error needs the generated runtime type.
    match dispatch_error {
        DispatchError::Token(TokenError::FundsUnavailable) => {
            println!("Alice has insufficient funds");
        }
        DispatchError::Module(error) => match error.as_root_error::<polkadot::Error>()? {
            polkadot::Error::Balances(polkadot::balances::Error::InsufficientBalance) => {
                println!("The balances pallet rejected the transfer for insufficient funds");
            }
            other => println!("Pallet error: {other:?}"),
        },
        other => println!("Dispatch error: {other}"),
    }
    Ok(())
}
