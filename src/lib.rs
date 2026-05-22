use enigo::{Button, Direction, Key};
use serde::{Deserialize, Serialize};

#[cfg(feature = "client")]
pub mod client;
#[cfg(feature = "server")]
pub mod server;

trait Packet: serde::Serialize + serde::de::DeserializeOwned {}

#[derive(Serialize, Deserialize, Debug)]
pub enum C2SPacket {
    Handshake {
        key: String,
    },
    MouseMotion {
        x: i32,
        y: i32,
    },
    MouseButton {
        button: Button,
        direction: Direction,
    },
    KeyboardInput {
        key: Key,
        direction: Direction,
    },
}

impl Packet for C2SPacket {}
