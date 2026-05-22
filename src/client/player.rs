#![allow(clippy::cast_possible_wrap)]
#![allow(clippy::cast_possible_truncation)]
use std::{
    io::{Read, Write},
    net::TcpStream,
    process::{Child, Command, Stdio},
    ptr,
    sync::mpsc::Sender,
};

use anyhow::Context as _;
pub use glfw;
use glfw::{Context, Glfw, GlfwReceiver, PWindow, WindowEvent};

use crate::{
    C2SPacket, Packet,
    client::gl::{Shader, ShaderKind, ShaderProgram},
};

const VERT_SRC: &str = r"#version 330 core
layout(location = 0) in vec2 aPos;
layout(location = 1) in vec2 aTex;
out vec2 vTex;

void main() {
    vTex = aTex;
    gl_Position = vec4(aPos, 0.0, 1.0);
}
";

const FRAG_SRC: &str = r"#version 330 core
in vec2 vTex;
out vec4 FragColor;
uniform sampler2D tex;

void main() {
    FragColor = texture(tex, vTex);
}
";

pub struct RTMPClientPlayer {
    pub ip: String,
    pub app_name: String,
    pub stream_key: String,

    pub stream_width: usize,
    pub stream_height: usize,

    pub frame: Vec<u8>,
    pub program: ShaderProgram,
    pub ffmpeg: Option<Child>,
    pub vao: u32,
    pub texture: u32,

    pub window: PWindow,
    pub events: GlfwReceiver<(f64, WindowEvent)>,
    pub glfw: Glfw,

    pub packet_tx: Sender<C2SPacket>,
}

impl RTMPClientPlayer {
    /// Opens an RTMP client player window without starting the main loop.
    ///
    /// # Errors
    ///
    /// This function will return an error if GLFW fails to initialize, or if GLFW fails to create
    /// the window.
    #[allow(clippy::too_many_lines)]
    pub fn new(
        ip: &str,
        app_name: &str,
        stream_key: &str,
        stream_width: usize,
        stream_height: usize,
        window_width: usize,
        window_height: usize,
    ) -> anyhow::Result<Self> {
        let program;
        let mut vao;
        let mut texture;
        let mut window;
        let events;
        let mut glfw;

        // GLFW initialization
        {
            glfw = glfw::init(glfw::fail_on_errors)?;

            (window, events) = glfw
                .create_window(
                    window_width as u32,
                    window_height as u32,
                    "RTMP Player",
                    glfw::WindowMode::Windowed,
                )
                .ok_or_else(|| anyhow::anyhow!("Failed to create GLFW window"))?;

            window.set_resizable(false);
            window.set_key_polling(true);
            window.set_mouse_button_polling(true);
            window.set_cursor_pos_polling(true);
            window.make_current();

            gl::load_with(|s| {
                window
                    .get_proc_address(s)
                    .map_or(ptr::null(), |p| p as *const _)
            });

            unsafe {
                gl::Viewport(0, 0, window_width as i32, window_height as i32);
                gl::Disable(gl::DEPTH_TEST);
            }

            let vs = Shader::new(VERT_SRC, ShaderKind::Vertex)?;
            let fs = Shader::new(FRAG_SRC, ShaderKind::Fragment)?;
            program = ShaderProgram::new(&vs, &fs)?;

            let vertices: [f32; 16] = [
                -1.0, -1.0, 0.0, 1.0, 1.0, -1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, -1.0, 1.0, 0.0, 0.0,
            ];
            let indices: [u32; 6] = [0, 1, 2, 2, 3, 0];

            let (mut vbo, mut ebo);
            (vao, vbo, ebo) = (0, 0, 0);

            unsafe {
                gl::GenVertexArrays(1, &raw mut vao);
                gl::GenBuffers(1, &raw mut vbo);
                gl::GenBuffers(1, &raw mut ebo);

                gl::BindVertexArray(vao);

                gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
                gl::BufferData(
                    gl::ARRAY_BUFFER,
                    (vertices.len() * size_of::<f32>()).cast_signed(),
                    vertices.as_ptr().cast(),
                    gl::STATIC_DRAW,
                );

                gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, ebo);
                gl::BufferData(
                    gl::ELEMENT_ARRAY_BUFFER,
                    (indices.len() * size_of::<u32>()).cast_signed(),
                    indices.as_ptr().cast(),
                    gl::STATIC_DRAW,
                );

                let stride = (4 * size_of::<f32>()) as i32;

                // position
                gl::EnableVertexAttribArray(0);
                gl::VertexAttribPointer(0, 2, gl::FLOAT, gl::FALSE, stride, ptr::null());

                // texcoord
                gl::EnableVertexAttribArray(1);
                gl::VertexAttribPointer(
                    1,
                    2,
                    gl::FLOAT,
                    gl::FALSE,
                    stride,
                    (2 * size_of::<f32>()) as *const _,
                );

                gl::BindVertexArray(0);
            }

            texture = 0;

            unsafe {
                gl::GenTextures(1, &raw mut texture);
                gl::BindTexture(gl::TEXTURE_2D, texture);
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR as i32);
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE as i32);
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as i32);

                gl::TexImage2D(
                    gl::TEXTURE_2D,
                    0,
                    gl::RGBA as i32,
                    stream_width as i32,
                    stream_height as i32,
                    0,
                    gl::RGBA,
                    gl::UNSIGNED_BYTE,
                    ptr::null(),
                );
            }
        }

        // TCP server initialization
        let client = TcpStream::connect(format!("{ip}:1930"))
            .context("failed to connect to enigo server")?;
        let mut writer = client.try_clone()?;

        let (packet_tx, packet_rx) = std::sync::mpsc::channel();

        std::thread::spawn(move || {
            while let Ok(packet) = packet_rx.recv() {
                if let Err(e) = Self::write_packet(&mut writer, &packet) {
                    eprintln!("failed to send packet: {e:#?}");
                }
            }
        });

        // send handshake
        packet_tx.send(C2SPacket::Handshake {
            key: stream_key.to_owned(),
        })?;

        Ok(Self {
            ip: ip.to_owned(),
            app_name: app_name.to_owned(),
            stream_key: stream_key.to_owned(),
            stream_width,
            stream_height,

            frame: vec![0u8; stream_width * stream_height * 4],
            ffmpeg: None,
            program,
            vao,
            texture,

            window,
            events,
            glfw,

            packet_tx,
        })
    }

    fn write_packet<T>(writer: &mut TcpStream, packet: &T) -> anyhow::Result<()>
    where
        T: Packet,
    {
        let data = postcard::to_stdvec(&packet)?;
        #[expect(clippy::cast_possible_truncation)]
        let len = data.len() as u32;

        writer.write_all(&len.to_le_bytes())?;
        writer.write_all(&data)?;

        Ok(())
    }

    /// Sends a packet to the TCP enigo server.
    ///
    /// # Errors
    ///
    /// This function will return an error if the channel fails to receive the packet.
    pub fn send_packet(&self, packet: C2SPacket) -> anyhow::Result<()> {
        Ok(self.packet_tx.send(packet)?)
    }

    /// Begins the FFMPEG stream.
    ///
    /// # Errors
    ///
    /// This function will return an error if it fails to spawn FFMPEG.
    #[allow(clippy::zombie_processes)]
    pub fn begin_stream(&mut self) -> anyhow::Result<()> {
        self.ffmpeg = Some(
            Command::new("ffmpeg")
                .args([
                    "-fflags",
                    "nobuffer",
                    "-flags",
                    "low_delay",
                    "-strict",
                    "experimental",
                    "-i",
                    &format!(
                        "rtmp://{}:1937/{}/{}",
                        self.ip, self.app_name, self.stream_key
                    ),
                    "-vf",
                    &format!(
                        "scale={}:{}:flags=lanczos",
                        self.stream_width, self.stream_height
                    ),
                    "-pix_fmt",
                    "rgba",
                    "-f",
                    "rawvideo",
                    "-",
                ])
                .stdout(Stdio::piped())
                .spawn()?,
        );

        Ok(())
    }

    /// Kills the FFMPEG stream.
    ///
    /// # Errors
    ///
    /// This function will return an error if another process killed FFMPEG.
    pub fn end_stream(&mut self) -> anyhow::Result<()> {
        if let Some(mut ffmpeg) = self.ffmpeg.take() {
            ffmpeg.kill()?;
        }

        Ok(())
    }

    /// Starts the main loop of this player, blocking the current thread.
    ///
    /// # Errors
    ///
    /// This function will return an error if the stream hasn't started, or
    /// if FFMPEG's stdout pipe is invalid, or if it fails to read from the pipe.
    pub fn main_loop<F>(&mut self, mut callback: F) -> anyhow::Result<()>
    where
        F: FnMut(&mut Self),
    {
        let Some(ref mut ffmpeg) = self.ffmpeg else {
            anyhow::bail!("Stream was not started!");
        };
        let mut stdout = ffmpeg
            .stdout
            .take()
            .ok_or_else(|| anyhow::anyhow!("Failed to get FFMPEG's stdout pipe"))?;

        while !self.window.should_close() {
            self.glfw.poll_events();

            stdout.read_exact(&mut self.frame)?;

            unsafe {
                gl::ClearColor(0.0, 0.0, 0.0, 1.0);
                gl::Clear(gl::COLOR_BUFFER_BIT);

                self.program.use_program();
                gl::ActiveTexture(gl::TEXTURE0);
                gl::BindTexture(gl::TEXTURE_2D, self.texture);

                // update texture
                gl::TexSubImage2D(
                    gl::TEXTURE_2D,
                    0,
                    0,
                    0,
                    self.stream_width as i32,
                    self.stream_height as i32,
                    gl::RGBA,
                    gl::UNSIGNED_BYTE,
                    self.frame.as_ptr().cast(),
                );

                // bind VAO and draw
                gl::BindVertexArray(self.vao);
                gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());
                gl::BindVertexArray(0);
            }

            (callback)(self);

            self.window.swap_buffers();
        }

        Ok(())
    }
}

impl Drop for RTMPClientPlayer {
    fn drop(&mut self) {
        let _ = self.end_stream();
    }
}
