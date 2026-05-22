use std::ops::{Add, Div, Mul, Sub};

use enigo::{Button, Direction};
use rdc_rs::{
    C2SPacket,
    client::player::{
        RTMPClientPlayer,
        glfw::{Action, Key as GKey},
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
                    let e_action = match action {
                        Action::Release => Direction::Release,
                        Action::Press => Direction::Click,
                        Action::Repeat => Direction::Press,
                    };
                    let e_button = match mouse_button {
                        glfw::MouseButton::Button1 => Button::Left,
                        glfw::MouseButton::Button2 => Button::Right,
                        glfw::MouseButton::Button3 => Button::Middle,
                        glfw::MouseButton::Button4 => Button::Back,
                        glfw::MouseButton::Button5 => Button::Forward,
                        glfw::MouseButton::Button6 => Button::ScrollUp,
                        glfw::MouseButton::Button7 => Button::ScrollDown,
                        glfw::MouseButton::Button8 => Button::ScrollLeft,
                    };
                    #[allow(clippy::cast_possible_truncation)]
                    let packet = C2SPacket::MouseButton {
                        button: e_button,
                        direction: e_action,
                    };
                    rtmp.send_packet(packet).unwrap();
                }
                glfw::WindowEvent::Key(key, _, action, _modifiers) => {
                    use enigo::Key;
                    use glfw::Key as GKey;

                    let e_action = match action {
                        Action::Release => Direction::Release,
                        Action::Press => Direction::Click,
                        Action::Repeat => Direction::Press,
                    };
                    let e_key = match key {
                        GKey::Space => Key::Space,
                        GKey::Comma => Key::OEMComma,
                        GKey::Minus => Key::OEMMinus,
                        GKey::Period => Key::OEMPeriod,
                        GKey::Num0 => Key::Num0,
                        GKey::Num1 => Key::Num1,
                        GKey::Num2 => Key::Num2,
                        GKey::Num3 => Key::Num3,
                        GKey::Num4 => Key::Num4,
                        GKey::Num5 => Key::Num5,
                        GKey::Num6 => Key::Num6,
                        GKey::Num7 => Key::Num7,
                        GKey::Num8 => Key::Num8,
                        GKey::Num9 => Key::Num9,
                        GKey::Equal | GKey::KpEqual => Key::OEMNECEqual,
                        GKey::A => Key::A,
                        GKey::B => Key::B,
                        GKey::C => Key::C,
                        GKey::D => Key::D,
                        GKey::E => Key::E,
                        GKey::F => Key::F,
                        GKey::G => Key::G,
                        GKey::H => Key::H,
                        GKey::I => Key::I,
                        GKey::J => Key::J,
                        GKey::K => Key::K,
                        GKey::L => Key::L,
                        GKey::M => Key::M,
                        GKey::N => Key::N,
                        GKey::O => Key::O,
                        GKey::P => Key::P,
                        GKey::Q => Key::Q,
                        GKey::R => Key::R,
                        GKey::S => Key::S,
                        GKey::T => Key::T,
                        GKey::U => Key::U,
                        GKey::V => Key::V,
                        GKey::W => Key::W,
                        GKey::X => Key::X,
                        GKey::Y => Key::Y,
                        GKey::Z => Key::Z,
                        GKey::Escape => Key::Escape,
                        GKey::Enter | GKey::KpEnter => Key::Return,
                        GKey::Tab => Key::Tab,
                        GKey::Backspace => Key::Backspace,
                        GKey::Insert => Key::Insert,
                        GKey::Delete => Key::Delete,
                        GKey::Right => Key::RightArrow,
                        GKey::Left => Key::LeftArrow,
                        GKey::Down => Key::DownArrow,
                        GKey::Up => Key::UpArrow,
                        GKey::PageUp => Key::PageUp,
                        GKey::PageDown => Key::PageDown,
                        GKey::Home => Key::Home,
                        GKey::End => Key::End,
                        GKey::CapsLock => Key::CapsLock,
                        GKey::NumLock => Key::Numlock,
                        GKey::Pause => Key::Pause,
                        GKey::F1 => Key::F1,
                        GKey::F2 => Key::F2,
                        GKey::F3 => Key::F3,
                        GKey::F4 => Key::F4,
                        GKey::F5 => Key::F5,
                        GKey::F6 => Key::F6,
                        GKey::F7 => Key::F7,
                        GKey::F8 => Key::F8,
                        GKey::F9 => Key::F9,
                        GKey::F10 => Key::F10,
                        GKey::F11 => Key::F11,
                        GKey::F12 => Key::F12,
                        GKey::F13 => Key::F13,
                        GKey::F14 => Key::F14,
                        GKey::F15 => Key::F15,
                        GKey::F16 => Key::F16,
                        GKey::F17 => Key::F17,
                        GKey::F18 => Key::F18,
                        GKey::F19 => Key::F19,
                        GKey::F20 => Key::F20,
                        GKey::F21 => Key::F21,
                        GKey::F22 => Key::F22,
                        GKey::F23 => Key::F23,
                        GKey::F24 => Key::F24,
                        GKey::KpDecimal => Key::Decimal,
                        GKey::KpDivide => Key::Divide,
                        GKey::KpMultiply => Key::Multiply,
                        GKey::KpSubtract => Key::Subtract,
                        GKey::KpAdd => Key::Add,
                        GKey::LeftShift => Key::LShift,
                        GKey::LeftControl => Key::LControl,
                        GKey::LeftAlt | GKey::RightAlt => Key::Alt,
                        #[allow(deprecated)]
                        GKey::LeftSuper | GKey::RightSuper => Key::Super,
                        GKey::RightShift => Key::RShift,
                        GKey::RightControl => Key::RControl,
                        GKey::Menu => Key::NavigationMenu,
                        _ => {
                            eprintln!("unknown key: {key:?}");
                            Key::None
                        }
                    };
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
