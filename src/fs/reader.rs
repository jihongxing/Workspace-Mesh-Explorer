use crate::core::models::{ViewerContent, ViewerNotice};
use std::fs;
use std::io::Read;
use std::path::Path;

const SOFT_TEXT_SIZE_LIMIT: u64 = 1024 * 1024;
const HARD_TEXT_SIZE_LIMIT: u64 = 8 * 1024 * 1024;
const HEX_PREVIEW_LIMIT: usize = 64 * 1024;

/// File content reader service
pub struct FileReader;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadMode {
    Default,
    ForceText,
    HexPreview,
}

impl FileReader {
    /// Read file content for the viewer with graceful fallback.
    pub fn read_for_viewer(path: &Path, mode: ReadMode) -> Result<ViewerContent, String> {
        if !path.exists() {
            return Err(format!("File does not exist: {}", path.display()));
        }

        if !path.is_file() {
            return Err(format!("Path is not a file: {}", path.display()));
        }

        let metadata = fs::metadata(path)
            .map_err(|e| format!("Failed to inspect file {}: {}", path.display(), e))?;
        let size = metadata.len();

        if mode == ReadMode::HexPreview {
            return Self::read_hex_preview(path, size);
        }

        if size > HARD_TEXT_SIZE_LIMIT {
            return Ok(ViewerContent::Notice(Self::size_notice(size, false)));
        }

        if mode == ReadMode::Default && size > SOFT_TEXT_SIZE_LIMIT {
            return Ok(ViewerContent::Notice(Self::size_notice(size, true)));
        }

        let bytes =
            fs::read(path).map_err(|e| format!("Failed to read file {}: {}", path.display(), e))?;

        if mode == ReadMode::ForceText {
            Ok(ViewerContent::Text {
                text: Self::force_decode_text(&bytes),
                is_forced: true,
                warning: Some(
                    "Opened in force-text mode. Some characters may be replaced or sanitized."
                        .to_string(),
                ),
            })
        } else if let Some(text) = Self::decode_text(&bytes) {
            Ok(ViewerContent::Text {
                text,
                is_forced: false,
                warning: None,
            })
        } else {
            Ok(ViewerContent::Notice(Self::binary_notice(size)))
        }
    }

    /// Backward-compatible text-only read helper.
    pub fn read_file(path: &Path) -> Result<String, String> {
        match Self::read_for_viewer(path, ReadMode::Default)? {
            ViewerContent::Text { text, .. } => Ok(text),
            ViewerContent::Hex { .. } | ViewerContent::Notice(_) => {
                Err(format!("File is not a text file: {}", path.display()))
            }
        }
    }

    /// Check if file content can be decoded as text.
    pub fn is_text_file(path: &Path) -> bool {
        fs::read(path)
            .ok()
            .and_then(|bytes| Self::decode_text(&bytes))
            .is_some()
    }

    fn size_notice(size: u64, can_force_open: bool) -> ViewerNotice {
        ViewerNotice {
            title: "File is large".to_string(),
            summary: format!(
                "This file is {} and was not opened automatically to keep the viewer responsive.",
                Self::format_bytes(size)
            ),
            detail: Some(format!(
                "Automatic preview is limited to {}. Force open is available up to {}. Hex preview is always available.",
                Self::format_bytes(SOFT_TEXT_SIZE_LIMIT),
                Self::format_bytes(HARD_TEXT_SIZE_LIMIT)
            )),
            can_force_open,
            can_open_hex: true,
        }
    }

    fn binary_notice(size: u64) -> ViewerNotice {
        ViewerNotice {
            title: "File may be binary".to_string(),
            summary: "This file does not look like regular UTF-8 or UTF-16 text.".to_string(),
            detail: Some(format!(
                "Size: {}. You can open a safe hex preview or force open it as text for a best-effort preview.",
                Self::format_bytes(size)
            )),
            can_force_open: true,
            can_open_hex: true,
        }
    }

    fn read_hex_preview(path: &Path, size: u64) -> Result<ViewerContent, String> {
        let file = fs::File::open(path)
            .map_err(|e| format!("Failed to read file {}: {}", path.display(), e))?;
        let mut preview = Vec::with_capacity(HEX_PREVIEW_LIMIT + 1);
        file.take((HEX_PREVIEW_LIMIT + 1) as u64)
            .read_to_end(&mut preview)
            .map_err(|e| format!("Failed to read file {}: {}", path.display(), e))?;

        let truncated = preview.len() > HEX_PREVIEW_LIMIT;
        if truncated {
            preview.truncate(HEX_PREVIEW_LIMIT);
        }

        Ok(ViewerContent::Hex {
            text: Self::hex_preview(&preview),
            byte_len: size,
            truncated,
        })
    }

    fn decode_text(bytes: &[u8]) -> Option<String> {
        if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            return String::from_utf8(bytes[3..].to_vec()).ok();
        }

        if bytes.starts_with(&[0xFF, 0xFE]) {
            return Self::decode_utf16(&bytes[2..], true);
        }

        if bytes.starts_with(&[0xFE, 0xFF]) {
            return Self::decode_utf16(&bytes[2..], false);
        }

        if bytes.contains(&0) {
            return None;
        }

        String::from_utf8(bytes.to_vec()).ok()
    }

    fn force_decode_text(bytes: &[u8]) -> String {
        let text = if bytes.starts_with(&[0xFF, 0xFE]) {
            Self::decode_utf16(&bytes[2..], true)
                .unwrap_or_else(|| String::from_utf8_lossy(bytes).into_owned())
        } else if bytes.starts_with(&[0xFE, 0xFF]) {
            Self::decode_utf16(&bytes[2..], false)
                .unwrap_or_else(|| String::from_utf8_lossy(bytes).into_owned())
        } else if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            String::from_utf8_lossy(&bytes[3..]).into_owned()
        } else {
            String::from_utf8_lossy(bytes).into_owned()
        };

        text.chars()
            .map(|ch| match ch {
                '\n' | '\r' | '\t' => ch,
                '\0' => ' ',
                _ if ch.is_control() => ' ',
                _ => ch,
            })
            .collect()
    }

    fn hex_preview(bytes: &[u8]) -> String {
        let preview = &bytes[..bytes.len().min(HEX_PREVIEW_LIMIT)];
        let mut lines = Vec::new();

        for (offset, chunk) in preview.chunks(16).enumerate() {
            let byte_column = chunk
                .iter()
                .map(|byte| format!("{byte:02X}"))
                .collect::<Vec<_>>()
                .join(" ");
            let padding = "   ".repeat(16 - chunk.len());
            let ascii_column: String = chunk
                .iter()
                .map(|byte| match byte {
                    0x20..=0x7E => char::from(*byte),
                    _ => '.',
                })
                .collect();

            lines.push(format!(
                "{:08X}  {}{}  {}",
                offset * 16,
                byte_column,
                padding,
                ascii_column
            ));
        }

        lines.join("\n")
    }

    fn decode_utf16(bytes: &[u8], little_endian: bool) -> Option<String> {
        if bytes.len() % 2 != 0 {
            return None;
        }

        let units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|chunk| {
                if little_endian {
                    u16::from_le_bytes([chunk[0], chunk[1]])
                } else {
                    u16::from_be_bytes([chunk[0], chunk[1]])
                }
            })
            .collect();

        String::from_utf16(&units).ok()
    }

    fn format_bytes(bytes: u64) -> String {
        const KB: u64 = 1024;
        const MB: u64 = 1024 * 1024;

        if bytes >= MB {
            format!("{:.1} MB", bytes as f64 / MB as f64)
        } else if bytes >= KB {
            format!("{:.1} KB", bytes as f64 / KB as f64)
        } else {
            format!("{bytes} B")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FileReader, ReadMode, HARD_TEXT_SIZE_LIMIT, HEX_PREVIEW_LIMIT, SOFT_TEXT_SIZE_LIMIT,
    };
    use crate::core::models::ViewerContent;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn reads_extensionless_and_special_named_text_files() {
        let dir = tempdir().expect("tempdir");

        let dockerfile = dir.path().join("Dockerfile");
        fs::write(&dockerfile, "FROM rust:1.80\nWORKDIR /app\n").expect("write Dockerfile");
        assert_eq!(
            FileReader::read_file(&dockerfile).expect("read Dockerfile"),
            "FROM rust:1.80\nWORKDIR /app\n"
        );

        let gomod = dir.path().join("go.mod");
        fs::write(&gomod, "module example.com/demo\n\ngo 1.23.0\n").expect("write go.mod");
        assert!(FileReader::read_file(&gomod).is_ok());

        let gosum = dir.path().join("go.sum");
        fs::write(
            &gosum,
            "github.com/example/lib v1.0.0 h1:abcdefghijklmnopqrstuvwxyz=\n",
        )
        .expect("write go.sum");
        assert!(FileReader::read_file(&gosum).is_ok());
    }

    #[test]
    fn returns_notice_for_binary_content() {
        let dir = tempdir().expect("tempdir");
        let file = dir.path().join("archive.bin");
        fs::write(&file, [0_u8, 159, 146, 150]).expect("write binary");

        let notice = FileReader::read_for_viewer(&file, ReadMode::Default).expect("read binary");
        match notice {
            ViewerContent::Notice(notice) => {
                assert!(notice.can_force_open);
                assert!(notice.can_open_hex);
                assert!(notice.title.contains("binary"));
            }
            ViewerContent::Text { .. } => panic!("binary file should not auto-open as text"),
            ViewerContent::Hex { .. } => panic!("binary file should not auto-open as hex"),
        }
    }

    #[test]
    fn reads_utf16_text_files() {
        let dir = tempdir().expect("tempdir");
        let file = dir.path().join("notes.txt");

        let mut bytes = vec![0xFF, 0xFE];
        for unit in "hello\n".encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        fs::write(&file, bytes).expect("write utf16 file");

        assert_eq!(FileReader::read_file(&file).expect("read utf16"), "hello\n");
    }

    #[test]
    fn can_force_open_binary_as_lossy_text() {
        let dir = tempdir().expect("tempdir");
        let file = dir.path().join("blob.dat");
        fs::write(&file, [0_u8, b'A', 0xFF, b'\n', b'B']).expect("write binary");

        let content =
            FileReader::read_for_viewer(&file, ReadMode::ForceText).expect("force open binary");
        match content {
            ViewerContent::Text {
                text, is_forced, ..
            } => {
                assert!(is_forced);
                assert!(text.contains('A'));
                assert!(text.contains('B'));
            }
            ViewerContent::Notice(_) => panic!("force open should return text content"),
            ViewerContent::Hex { .. } => panic!("force open should not return hex content"),
        }
    }

    #[test]
    fn returns_notice_for_large_file_before_loading_full_text() {
        let dir = tempdir().expect("tempdir");
        let file = dir.path().join("large.log");
        let content = "a".repeat((SOFT_TEXT_SIZE_LIMIT as usize) + 16);
        fs::write(&file, content).expect("write large file");

        let result =
            FileReader::read_for_viewer(&file, ReadMode::Default).expect("inspect large file");
        match result {
            ViewerContent::Notice(notice) => {
                assert!(notice.can_force_open);
                assert!(notice.can_open_hex);
                assert!(notice.title.contains("large"));
            }
            ViewerContent::Text { .. } => panic!("large file should not auto-open"),
            ViewerContent::Hex { .. } => panic!("large file should not auto-open as hex"),
        }
    }

    #[test]
    fn can_open_hex_preview_for_binary_files() {
        let dir = tempdir().expect("tempdir");
        let file = dir.path().join("blob.bin");
        fs::write(&file, [0x48, 0x69, 0x00, 0xFF, 0x20, 0x41]).expect("write binary");

        let result =
            FileReader::read_for_viewer(&file, ReadMode::HexPreview).expect("open hex preview");
        match result {
            ViewerContent::Hex {
                text,
                byte_len,
                truncated,
            } => {
                assert_eq!(byte_len, 6);
                assert!(!truncated);
                assert!(text.contains("00000000"));
                assert!(text.contains("48 69 00 FF 20 41"));
                assert!(text.contains("Hi.. A"));
            }
            ViewerContent::Text { .. } => panic!("hex preview should not return text"),
            ViewerContent::Notice(_) => panic!("hex preview should not return notice"),
        }
    }

    #[test]
    fn hex_preview_is_truncated_for_large_files() {
        let dir = tempdir().expect("tempdir");
        let file = dir.path().join("large.bin");
        fs::write(&file, vec![0xAB; HEX_PREVIEW_LIMIT + 32]).expect("write large binary");

        let result =
            FileReader::read_for_viewer(&file, ReadMode::HexPreview).expect("open hex preview");
        match result {
            ViewerContent::Hex {
                byte_len,
                truncated,
                ..
            } => {
                assert_eq!(byte_len as usize, HEX_PREVIEW_LIMIT + 32);
                assert!(truncated);
            }
            ViewerContent::Text { .. } => panic!("hex preview should not return text"),
            ViewerContent::Notice(_) => panic!("hex preview should not return notice"),
        }
    }

    #[test]
    fn hex_preview_still_works_for_very_large_files() {
        let dir = tempdir().expect("tempdir");
        let file = dir.path().join("huge.bin");
        fs::write(&file, vec![0xCD; (HARD_TEXT_SIZE_LIMIT as usize) + 128])
            .expect("write huge binary");

        let result =
            FileReader::read_for_viewer(&file, ReadMode::HexPreview).expect("open hex preview");
        match result {
            ViewerContent::Hex {
                byte_len,
                truncated,
                ..
            } => {
                assert_eq!(byte_len, HARD_TEXT_SIZE_LIMIT + 128);
                assert!(truncated);
            }
            ViewerContent::Text { .. } => panic!("hex preview should not return text"),
            ViewerContent::Notice(_) => panic!("hex preview should not return notice"),
        }
    }
}
