use super::{File, Pack};
use crate::process::sha256::sha256_hex;
use flate2::{write::DeflateEncoder, Compression, Crc};
use std::io::Write;
use std::path::PathBuf;

// A folder of its own for one test, gone afterwards.
pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new(name: &str) -> Self {
        let own = format!("tcursor-models-{name}-{}", std::process::id());
        let root = std::env::temp_dir().join(own);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// A zip with every second file packed.
pub fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for (i, (name, body)) in files.iter().enumerate() {
        let mut sum = Crc::new();
        sum.update(body);
        let packed = i % 2 == 0;
        let small = match packed {
            true => {
                let mut e = DeflateEncoder::new(Vec::new(), Compression::fast());
                e.write_all(body).unwrap();
                e.finish().unwrap()
            }
            false => body.to_vec(),
        };
        let mut head = vec![20, 0, 0, 0, if packed { 8 } else { 0 }, 0, 0, 0, 0, 0];
        for n in [sum.sum(), small.len() as u32, body.len() as u32] {
            head.extend(n.to_le_bytes());
        }
        head.extend((name.len() as u16).to_le_bytes());
        head.extend([0, 0]);
        list.extend(b"PK\x01\x02\x14\0");
        list.extend(&head);
        list.extend([0; 10]);
        list.extend((out.len() as u32).to_le_bytes());
        list.extend(name.as_bytes());
        out.extend(b"PK\x03\x04");
        out.extend(&head);
        out.extend(name.as_bytes());
        out.extend(small);
    }
    let start = out.len() as u32;
    out.extend(&list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend([(files.len() as u16).to_le_bytes(); 2].concat());
    out.extend((list.len() as u32).to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend([0, 0]);
    out
}

// What a server has: the name there, the place here, and what is in it.
pub type Has<'a> = (&'static str, &'static str, &'a [u8]);

pub fn needing(
    key: &'static str,
    host: &str,
    files: &[Has],
    needs: &'static [&'static Pack],
) -> &'static Pack {
    let one = |(name, to, body): &Has| File {
        url: format!("{host}/{name}").leak(),
        to,
        bytes: body.len() as u64,
        sha256: sha256_hex(body).leak(),
        holds: if name.ends_with(".zip") { "sd-cli" } else { "" },
    };
    let files: Vec<File> = files.iter().map(one).collect();
    Box::leak(Box::new(Pack {
        key,
        files: files.leak(),
        needs,
    }))
}

pub fn pack(key: &'static str, host: &str, files: &[Has]) -> &'static Pack {
    needing(key, host, files, &[])
}
