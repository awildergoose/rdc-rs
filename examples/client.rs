use std::ops::{Add, Div, Mul, Sub};

use rdc_rs::{
    C2SPacket,
    client::{
        helpers::{map_glfw_action, map_glfw_key, map_glfw_mouse_button},
        player::{
            RTMPClientPlayer,
            glfw::{Action, Key as GKey},
        },
    },
};

fn remap<T>(value: T, istart: T, istop: T, ostart: T, ostop: T) -> T
where
    T: Copy + Add<Output = T> + Sub<Output = T> + Mul<Output = T> + Div<Output = T>,
{
    ostart + (ostop - ostart) * ((value - istart) / (istop - istart))
}

#[allow(clippy::too_many_lines)]
fn main() -> anyhow::Result<()> {
    const STREAM_WIDTH: usize = 1280;
    const STREAM_HEIGHT: usize = 1024;
    const WINDOW_WIDTH: usize = 800;
    const WINDOW_HEIGHT: usize = 600;

    let mut rtmp = RTMPClientPlayer::new(
        "localhost",
        "simple_messenger_rtmp",
        "supersecrethash",
        STREAM_WIDTH,
        STREAM_HEIGHT,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?;
    rtmp.begin_stream()?;

    rtmp.main_loop(|rtmp| {
        for (_, event) in glfw::flush_messages(&rtmp.events) {
            if let glfw::WindowEvent::Key(GKey::Escape, _, Action::Press, _) = event {
                rtmp.window.set_should_close(true);
            }

            match event {
                #[allow(clippy::cast_precision_loss)]
                glfw::WindowEvent::CursorPos(x, y) => {
                    let x = remap::<f64>(x, 0., WINDOW_WIDTH as f64, 0., STREAM_WIDTH as f64);
                    let y = remap::<f64>(y, 0., WINDOW_HEIGHT as f64, 0., STREAM_HEIGHT as f64);
                    #[allow(clippy::cast_possible_truncation)]
                    let packet = C2SPacket::MouseMotion {
                        x: x as i32,
                        y: y as i32,
                    };
                    rtmp.send_packet(packet).unwrap();
                }
                glfw::WindowEvent::MouseButton(mouse_button, action, _modifiers) => {
                    let e_action = map_glfw_action(action);
                    let e_button = map_glfw_mouse_button(mouse_button);
                    #[allow(clippy::cast_possible_truncation)]
                    let packet = C2SPacket::MouseButton {
                        button: e_button,
                        direction: e_action,
                    };
                    rtmp.send_packet(packet).unwrap();
                }
                glfw::WindowEvent::Key(key, _, action, _modifiers) => {
                    let e_action = map_glfw_action(action);
                    let e_key = map_glfw_key(key);
                    rtmp.send_packet(C2SPacket::KeyboardInput {
                        key: e_key,
                        direction: e_action,
                    })
                    .unwrap();
                }
                _ => {}
            }
        }
    })?;

    rtmp.end_stream()?;

    Ok(())
}
