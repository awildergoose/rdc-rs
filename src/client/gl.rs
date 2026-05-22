use std::{ffi::CString, ptr};

use gl::types;

const SHADER_ERROR_LOG_CAPACITY: usize = 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum ShaderKind {
    Vertex,
    Fragment,
}

impl ShaderKind {
    #[must_use]
    pub const fn as_gl(&self) -> types::GLenum {
        match self {
            Self::Vertex => gl::VERTEX_SHADER,
            Self::Fragment => gl::FRAGMENT_SHADER,
        }
    }
}

pub struct Shader {
    id: types::GLuint,
    kind: ShaderKind,
}

impl Shader {
    /// Creates a new `Shader` from source `src` and kind `kind`.
    ///
    /// # Errors
    ///
    /// This function will return an error if the shader fails to compile.
    pub fn new(src: &str, kind: ShaderKind) -> anyhow::Result<Self> {
        unsafe {
            let shader = gl::CreateShader(kind.as_gl());
            let c_str = CString::new(src.as_bytes())?;
            gl::ShaderSource(shader, 1, &c_str.as_ptr(), ptr::null());
            gl::CompileShader(shader);

            let mut success = 0;
            gl::GetShaderiv(shader, gl::COMPILE_STATUS, &raw mut success);

            if success == 0 {
                let mut buf: Vec<u8> = Vec::with_capacity(SHADER_ERROR_LOG_CAPACITY);
                gl::GetShaderInfoLog(
                    shader,
                    SHADER_ERROR_LOG_CAPACITY.try_into()?,
                    ptr::null_mut(),
                    buf.as_mut_ptr().cast::<i8>(),
                );
                anyhow::bail!(
                    "Failed to compile shader: {}",
                    String::from_utf8_lossy(&buf)
                );
            }

            Ok(Self { id: shader, kind })
        }
    }
}

pub struct ShaderProgram {
    id: types::GLuint,
}

impl ShaderProgram {
    /// Creates a new `ShaderProgram` from the `vertex` and `fragment` shaders.
    ///
    /// # Errors
    ///
    /// This function will return an error if we fail to link the shaders.
    pub fn new(vertex: &Shader, fragment: &Shader) -> anyhow::Result<Self> {
        debug_assert_eq!(vertex.kind, ShaderKind::Vertex);
        debug_assert_eq!(fragment.kind, ShaderKind::Fragment);

        unsafe {
            let prog = gl::CreateProgram();
            gl::AttachShader(prog, vertex.id);
            gl::AttachShader(prog, fragment.id);
            gl::LinkProgram(prog);

            let mut success = 0;
            gl::GetProgramiv(prog, gl::LINK_STATUS, &raw mut success);

            if success == 0 {
                let mut buf: Vec<u8> = Vec::with_capacity(SHADER_ERROR_LOG_CAPACITY);
                gl::GetProgramInfoLog(
                    prog,
                    SHADER_ERROR_LOG_CAPACITY.try_into()?,
                    ptr::null_mut(),
                    buf.as_mut_ptr().cast::<i8>(),
                );
                anyhow::bail!(
                    "Failed to link shader program: {}",
                    String::from_utf8_lossy(&buf)
                );
            }

            // we can 'delete' these just fine because the shaders will only get deleted
            // when our shader program gets deleted too
            // there's the edge case of multiple shader programs using the same
            // v/f shader but that's okay for our use case
            gl::DeleteShader(vertex.id);
            gl::DeleteShader(fragment.id);

            Ok(Self { id: prog })
        }
    }

    pub fn use_program(&self) {
        unsafe {
            gl::UseProgram(self.id);
        }
    }
}
