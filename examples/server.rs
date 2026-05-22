use std::sync::Arc;

use rdc_rs::server::host_server;

fn main() -> anyhow::Result<()> {
    let ffmpeg = host_server("localhost", "simple_messenger_rtmp", "supersecrethash")?;
    Arc::into_inner(ffmpeg)
        .expect("unable to take ownership to wait on ffmpeg scheduler")
        .wait()?;

    Ok(())
}
