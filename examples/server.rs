use std::time::Duration;

use rdc_rs::server::host_server;

fn main() -> anyhow::Result<()> {
    let (ffmpeg, kill_rx) = host_server("localhost", "simple_messenger_rtmp", "supersecrethash")?;

    while !ffmpeg.is_ended() {
        if kill_rx.try_recv().is_ok() {
            ffmpeg.stop();
            break;
        }

        std::thread::sleep(Duration::from_millis(50));
    }

    Ok(())
}
