use std::process::ExitCode;

use tracing_subscriber::filter::LevelFilter;

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_max_level(LevelFilter::INFO)
        .init();

    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            match server::run().await {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    tracing::error!("failed to run server. reason: {:#?}", err);
                    ExitCode::FAILURE
                }
            }
        })
}
