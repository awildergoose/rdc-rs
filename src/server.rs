use std::{
    io::Read,
    net::{TcpListener, TcpStream},
    sync::{Arc, atomic::AtomicBool},
};

use anyhow::Context;
use enigo::{Enigo, Keyboard, Mouse, Settings};
use ez_ffmpeg::{
    FfmpegContext, FfmpegScheduler, Input, core::scheduler::ffmpeg_scheduler,
    rtmp::embed_rtmp_server::EmbedRtmpServer,
};

use crate::{C2SPacket, Packet};

fn read_packet<T>(reader: &mut TcpStream) -> anyhow::Result<T>
where
    T: Packet,
{
    let mut size_buf = [0u8; 4];
    reader.read_exact(&mut size_buf)?;

    let size = u32::from_le_bytes(size_buf);
    let mut buf = vec![0u8; size as usize];
    reader.read_exact(&mut buf)?;

    let packet = postcard::from_bytes(&buf)?;
    Ok(packet)
}

/// Starts an RTMP server on host `host` with `app_name` name and key `stream_key`
///
/// # Errors
///
/// This function will return an error if it fails to start the RTMP server or
/// if a stream with the same key already exists, the server is not ready, or an internal error occurs,
/// or if FFMPEG fails to start.
pub fn host_server(
    host: &str,
    app_name: &str,
    stream_key: &str,
) -> anyhow::Result<Arc<FfmpegScheduler<ffmpeg_scheduler::Running>>> {
    let server = EmbedRtmpServer::new(format!("{host}:1937")).start()?;

    let output = server
        .create_rtmp_input(app_name, stream_key)?
        .set_video_codec("libx264")
        .set_video_codec_opt("preset", "veryfast")
        .set_video_codec_opt("tune", "zerolatency")
        .set_video_codec_opt("pix_fmt", "yuv444p")
        .set_video_codec_opt("bf", "0")
        .set_video_codec_opt("g", "30");

    let input = Input::from("desktop")
        .set_format("gdigrab")
        .set_input_opt("fps", "30");

    let (kill_switch_tx, kill_switch_rx) = std::sync::mpsc::channel();

    // TCP server
    {
        // TCP server initialization
        let srv =
            TcpListener::bind(format!("{host}:1930")).context("failed to start TCP server")?;
        let stream_key_clone = stream_key.to_owned();

        std::thread::spawn(move || {
            let res = std::thread::spawn(move || -> anyhow::Result<()> {
                let Ok((client, _addr)) = srv.accept() else {
                    anyhow::bail!("failed to accept client");
                };

                let mut reader = client.try_clone()?;
                let writer = client.try_clone()?;

                let handshaked = AtomicBool::new(false);
                let mut enigo = Enigo::new(&Settings::default())?;
                // This is needed on Windows to respect the user's scaling settings.
                #[cfg(target_os = "windows")]
                enigo::set_dpi_awareness()
                    .map_err(|()| anyhow::anyhow!("failed to set DPI awareness for enigo"))?;

                while let Ok(packet) = read_packet::<C2SPacket>(&mut reader) {
                    match packet {
                        C2SPacket::Handshake { key } => {
                            if key != stream_key_clone {
                                eprintln!("bad handshake host");
                                let _ = writer.shutdown(std::net::Shutdown::Both);
                                break;
                            }

                            handshaked.store(true, std::sync::atomic::Ordering::Relaxed);
                        }
                        C2SPacket::MouseMotion { x, y } => {
                            enigo.move_mouse(x, y, enigo::Coordinate::Abs)?;
                        }
                        C2SPacket::MouseButton { button, direction } => {
                            enigo.button(button, direction)?;
                        }
                        C2SPacket::KeyboardInput { key, direction } => {
                            enigo.key(key, direction)?;
                        }
                    }
                }

                Ok(())
            })
            .join();

            if let Err(e) = res {
                eprintln!("enigo thread failed: {e:#?}");
            } else {
                println!("enigo thread dead");
            }

            if let Err(e) = kill_switch_tx.send(()) {
                eprintln!("failed to send kill switch: {e:#?}");
            }
        });
    }

    let ffmpeg = Arc::new(
        FfmpegContext::builder()
            .input(input)
            .output(output)
            .build()?
            .start()?,
    );

    let ffmpeg_weak = Arc::downgrade(&ffmpeg);
    std::thread::spawn(move || {
        if kill_switch_rx.recv().is_ok() {
            println!("got call to the kill switch");

            // TODO: this always returns None? what the hell
            match ffmpeg_weak.upgrade() {
                Some(ff_arc) => match Arc::try_unwrap(ff_arc) {
                    Ok(scheduler) => {
                        scheduler.abort();
                    }
                    Err(_still_shared) => {
                        eprintln!("unable to take ownership to abort ffmpeg scheduler");
                    }
                },
                None => {
                    println!("ffmpeg scheduler already dropped");
                }
            }
        }
    });

    Ok(ffmpeg)
}
