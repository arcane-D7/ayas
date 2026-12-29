//! Validated CPU image sources and deterministic pixel checksums.
use crate::context::GpuError;
use std::collections::HashMap;

/// One owned RGBA image waiting for a GPU upload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageSource {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Row-major RGBA8 bytes.
    pub rgba: Vec<u8>,
}

/// CPU-side image source registry. GPU upload is performed by renderers.
#[derive(Debug, Default, Clone)]
pub struct TextureStore {
    images: HashMap<String, ImageSource>,
}

impl TextureStore {
    /// Inserts or replaces an image after validating its exact byte length.
    pub fn insert(
        &mut self,
        source: &str,
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    ) -> Result<(), GpuError> {
        let expected = width as usize * height as usize * 4;
        if width == 0 || height == 0 || rgba.len() != expected {
            return Err(GpuError::Unsupported(format!(
                "RGBA image length must be {expected} bytes for {width}x{height}"
            )));
        }
        self.images.insert(
            source.to_owned(),
            ImageSource {
                width,
                height,
                rgba,
            },
        );
        Ok(())
    }
    /// Returns an image source by identifier.
    pub fn get(&self, source: &str) -> Option<&ImageSource> {
        self.images.get(source)
    }
    /// Returns the number of registered images.
    pub fn len(&self) -> usize {
        self.images.len()
    }
    /// Returns whether no images are registered.
    pub fn is_empty(&self) -> bool {
        self.images.is_empty()
    }
}

/// Computes an FNV-1a checksum over RGBA bytes.
pub fn checksum_rgba(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_store_and_checksum_is_stable() {
        let mut store = TextureStore::default();
        assert!(store.insert("bad", 2, 2, vec![0; 3]).is_err());
        assert!(store.insert("ok", 1, 1, vec![1, 2, 3, 4]).is_ok());
        assert_eq!(
            store.get("ok").map(|image| image.rgba.as_slice()),
            Some(&[1, 2, 3, 4][..])
        );
        assert_eq!(checksum_rgba(&[1, 2, 3]), checksum_rgba(&[1, 2, 3]));
    }
}
