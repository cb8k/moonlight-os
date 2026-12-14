//! Bounded SD-card reader for generated Moonlight CJK font packs.
//!
//! Font packs are streamed one glyph at a time. The complete CJK atlas remains
//! on the SD card; rendering uses a fixed 200-byte stack buffer per glyph.

use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

use crate::app::display::{UiFontPackChoice, UiFontPackName, FONT_PACKS_ROOT};

const HEADER_LEN: u64 = 20;
const MAGIC: &[u8; 4] = b"MLF1";
const VERSION: u16 = 1;
const MAX_FONT_PACKS: usize = 16;
const MAX_METADATA_BYTES: u64 = 1024;

pub(crate) struct FontPackReader {
    file: File,
    pixel_size: u8,
}

impl FontPackReader {
    pub(crate) fn open(name: &str, pixel_size: u8) -> io::Result<Self> {
        let name = UiFontPackName::parse(name).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid Moonlight font pack name",
            )
        })?;
        if name.is_builtin() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "built-in CJK font has no SD-card pack",
            ));
        }
        Self::open_path(
            Path::new(FONT_PACKS_ROOT).join(name.as_str()).as_path(),
            pixel_size,
        )
    }

    fn open_path(path: &Path, pixel_size: u8) -> io::Result<Self> {
        if !matches!(pixel_size, 26 | 32 | 40) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unsupported Moonlight font strike",
            ));
        }

        let mut file = File::open(path.join(format!("CJK_{pixel_size}.MLF")))?;
        let mut header = [0u8; HEADER_LEN as usize];
        file.read_exact(&mut header)?;

        let version = u16::from_le_bytes([header[4], header[5]]);
        let recorded_size = u16::from_le_bytes([header[6], header[7]]);
        let glyph_count = u32::from_le_bytes([header[8], header[9], header[10], header[11]]);
        let recorded_fingerprint = u64::from_le_bytes([
            header[12], header[13], header[14], header[15], header[16], header[17], header[18],
            header[19],
        ]);

        let expected_count = crate::app::typography::cjk_assets::CODEPOINTS.len();
        let row_bytes = u64::from(pixel_size).div_ceil(8);
        let expected_len = HEADER_LEN + u64::from(glyph_count) * row_bytes * u64::from(pixel_size);
        if &header[..4] != MAGIC
            || version != VERSION
            || recorded_size != u16::from(pixel_size)
            || glyph_count as usize != expected_count
            || recorded_fingerprint != codepoint_fingerprint()
            || file.metadata()?.len() != expected_len
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Moonlight font pack header or size is invalid",
            ));
        }

        Ok(Self { file, pixel_size })
    }

    pub(crate) fn read_glyph(&mut self, index: usize, buffer: &mut [u8; 200]) -> io::Result<usize> {
        let row_bytes = usize::from(self.pixel_size).div_ceil(8);
        let glyph_bytes = row_bytes * usize::from(self.pixel_size);
        let offset = HEADER_LEN
            .checked_add(
                (index as u64)
                    .checked_mul(glyph_bytes as u64)
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidInput, "font glyph offset overflow")
                    })?,
            )
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "font offset overflow"))?;
        self.file.seek(SeekFrom::Start(offset))?;
        self.file.read_exact(&mut buffer[..glyph_bytes])?;
        Ok(glyph_bytes)
    }
}

/// List complete, structurally valid font packs without loading their glyphs.
/// The returned catalog always starts with the built-in fallback and is
/// bounded so a damaged card cannot create an unbounded scan or UI list.
pub(crate) fn scan(root: &Path) -> io::Result<Vec<UiFontPackChoice>> {
    let mut choices = vec![UiFontPackChoice::builtin()];
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(choices),
        Err(error) => return Err(error),
    };
    let mut entries = entries
        .take(MAX_FONT_PACKS * 4)
        .collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name().to_string_lossy().to_ascii_lowercase());

    for entry in entries {
        if choices.len() > MAX_FONT_PACKS || !entry.file_type()?.is_dir() {
            continue;
        }
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        let Ok(id) = UiFontPackName::parse(name) else {
            continue;
        };
        if id.is_builtin() {
            continue;
        }
        let path = entry.path();
        if [26, 32, 40]
            .into_iter()
            .all(|size| FontPackReader::open_path(&path, size).is_ok())
        {
            choices.push(UiFontPackChoice {
                id,
                label: read_display_name(&path).unwrap_or_else(|| name.to_owned()),
            });
        }
    }
    Ok(choices)
}

fn read_display_name(path: &Path) -> Option<String> {
    let metadata_path: PathBuf = path.join("FONT.TXT");
    if fs::metadata(&metadata_path).ok()?.len() > MAX_METADATA_BYTES {
        return None;
    }
    let mut contents = String::new();
    File::open(metadata_path)
        .ok()?
        .take(MAX_METADATA_BYTES)
        .read_to_string(&mut contents)
        .ok()?;
    let value = contents.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        key.trim()
            .eq_ignore_ascii_case("display_name")
            .then_some(value.trim())
    })?;
    let label = value
        .chars()
        .filter(|character| {
            !character.is_control()
                && !matches!(*character, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
        })
        .take(20)
        .collect::<String>();
    (!label.is_empty()).then_some(label)
}

fn codepoint_fingerprint() -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for codepoint in crate::app::typography::cjk_assets::CODEPOINTS {
        for byte in codepoint.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

#[cfg(test)]
mod tests {
    use std::{
        fs::{self, File},
        io::Write,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::{codepoint_fingerprint, scan, HEADER_LEN, MAGIC, VERSION};

    #[test]
    fn scan_lists_only_complete_font_packs_and_reads_a_bounded_label() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("moonlight-font-packs-{nonce}"));
        let valid = root.join("NTSERIF");
        let incomplete = root.join("BROKEN");
        fs::create_dir_all(&valid).unwrap();
        fs::create_dir_all(&incomplete).unwrap();

        for size in [26u8, 32, 40] {
            let mut file = File::create(valid.join(format!("CJK_{size}.MLF"))).unwrap();
            file.write_all(MAGIC).unwrap();
            file.write_all(&VERSION.to_le_bytes()).unwrap();
            file.write_all(&u16::from(size).to_le_bytes()).unwrap();
            file.write_all(
                &u32::try_from(crate::app::typography::cjk_assets::CODEPOINTS.len())
                    .unwrap()
                    .to_le_bytes(),
            )
            .unwrap();
            file.write_all(&codepoint_fingerprint().to_le_bytes())
                .unwrap();
            let row_bytes = u64::from(size).div_ceil(8);
            let total = HEADER_LEN
                + u64::try_from(crate::app::typography::cjk_assets::CODEPOINTS.len()).unwrap()
                    * row_bytes
                    * u64::from(size);
            file.set_len(total).unwrap();
        }
        fs::write(valid.join("FONT.TXT"), "display_name=Noto Serif SC\n").unwrap();
        fs::write(incomplete.join("CJK_26.MLF"), "broken").unwrap();

        let choices = scan(&root).unwrap();
        assert_eq!(choices.len(), 2);
        assert!(choices[0].id.is_builtin());
        assert_eq!(choices[1].id.as_str(), "NTSERIF");
        assert_eq!(choices[1].label, "Noto Serif SC");

        fs::remove_dir_all(root).unwrap();
    }
}
