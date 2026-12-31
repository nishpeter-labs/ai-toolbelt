//! Writing and naming files.
use crate::Result;
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Kinds of file written already packed, with Brotli at its strongest. Vercel packs the rest as it sends them, but
/// quickly, so its files come out about a fifth bigger. vercel.json tells browsers these are packed. Only files a
/// page's own code asks for are: anything else on the web may ask for a page without knowing Brotli. Pictures are
/// left to Vercel, since some browsers and proxies fail to show a packed picture.
const PACKED: [&str; 3] = ["js", "wasm", "json"];

/// dist/, where the site is written.
pub struct Out(PathBuf);

impl Out {
    /// An empty dist/ holding public/, ready for the rest.
    pub fn fresh(dist: PathBuf, root: &Path) -> Result<Self> {
        if dist.exists() {
            fs::remove_dir_all(&dist)?;
        }
        copy_folder(&root.join("public"), &dist)?;
        Ok(Self(dist))
    }

    pub fn write(&self, file: &str, body: impl AsRef<[u8]>) -> Result<()> {
        let path = self.0.join(file);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        Ok(fs::write(path, body)?)
    }

    /// Whether an address such as /assets/boot-0123456789.js has a file.
    pub fn has(&self, address: &str) -> bool {
        address
            .strip_prefix('/')
            .is_some_and(|file| self.0.join(file).is_file())
    }

    /// A file that can be kept forever, because its name changes whenever its contents do. Returns its address.
    pub fn asset(&self, name: &str, ext: &str, body: impl AsRef<[u8]>) -> Result<String> {
        let body = body.as_ref();
        let to = format!("/assets/{name}-{}.{ext}", fingerprint(body));
        if PACKED.contains(&ext) {
            self.write(&to[1..], packed(body)?)?;
        } else {
            self.write(&to[1..], body)?;
        }
        Ok(to)
    }
}

fn packed(body: &[u8]) -> io::Result<Vec<u8>> {
    let params = brotli::enc::BrotliEncoderParams {
        quality: 11,
        lgwin: 22,
        size_hint: body.len(),
        ..Default::default()
    };
    let mut out = vec![];
    brotli::BrotliCompress(&mut &*body, &mut out, &params)?;
    Ok(out)
}

pub fn sha256(body: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    Sha256::digest(body)
        .chunks(3)
        .map(|c| {
            let n =
                u32::from(c[0]) << 16 | u32::from(*c.get(1).unwrap_or(&0)) << 8 | u32::from(*c.get(2).unwrap_or(&0));
            (0..4)
                .map(|i| {
                    if i > c.len() {
                        '='
                    } else {
                        ABC[(n >> (18 - 6 * i) & 63) as usize] as char
                    }
                })
                .collect::<String>()
        })
        .collect()
}
pub fn fingerprint(body: &[u8]) -> String {
    Sha256::digest(body)
        .iter()
        .take(5)
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for f in fs::read_dir(from)?.flatten() {
        if f.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if f.file_type()?.is_dir() {
            copy_folder(&f.path(), &to.join(f.file_name()))?;
        } else {
            fs::copy(f.path(), to.join(f.file_name()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fingerprints_match_the_standard() {
        assert_eq!(sha256(b"abc"), "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0=");
    }
}
