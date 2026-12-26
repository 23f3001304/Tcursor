use super::fit::Canvas;
use std::sync::{Arc, Mutex, Weak};
use wgc_windows::Graphics::DirectX::Direct3D11::IDirect3DSurface;
use wgc_windows::Win32::Graphics::Direct3D11::ID3D11Device;

type Shelf = Mutex<Vec<Canvas>>;

pub struct Pool {
    device: ID3D11Device,
    dims: (u32, u32),
    shelf: Arc<Shelf>,
}

impl Pool {
    pub fn new(device: &ID3D11Device, dims: (u32, u32)) -> Self {
        Self {
            device: device.clone(),
            dims,
            shelf: Arc::default(),
        }
    }

    #[cfg(test)]
    pub fn made(&self) -> usize {
        Arc::weak_count(&self.shelf) + self.shelf.lock().unwrap().len()
    }

    pub fn take(&self) -> anyhow::Result<Picture> {
        let spare = self.shelf.lock().unwrap_or_else(|e| e.into_inner()).pop();
        let canvas = match spare {
            Some(c) => c,
            None => Canvas::new(&self.device, self.dims)?,
        };
        Ok(Picture {
            canvas: Some(canvas),
            shelf: Arc::downgrade(&self.shelf),
        })
    }
}

// INVARIANT: the encoder reads a picture some time after it was handed over. A picture goes back
// on the shelf only when its last owner drops it, so nothing is drawn into one still being read.
pub struct Picture {
    canvas: Option<Canvas>,
    shelf: Weak<Shelf>,
}

impl Picture {
    #[cfg(test)]
    pub fn blank() -> Self {
        Self {
            canvas: None,
            shelf: Weak::new(),
        }
    }

    pub fn canvas(&self) -> &Canvas {
        self.canvas.as_ref().expect("held until drop")
    }

    pub fn surface(&self) -> IDirect3DSurface {
        self.canvas().surface()
    }
}

impl Drop for Picture {
    fn drop(&mut self) {
        if let (Some(canvas), Some(shelf)) = (self.canvas.take(), self.shelf.upgrade()) {
            shelf.lock().unwrap_or_else(|e| e.into_inner()).push(canvas);
        }
    }
}
