//! RIFF/WAVE parsing for the reply audio the Bridge returns.
//!
//! ffmpeg writes encoder metadata in a `LIST` chunk before `data`, so the PCM
//! payload does not start at byte 44. Playing from a fixed offset feeds header
//! bytes into I2S, which is heard as silence.

/// Locate the PCM payload by walking RIFF chunks.
///
/// Returns `None` when the container is not a WAVE file or has no `data` chunk.
#[must_use]
pub fn pcm_payload(bytes: &[u8]) -> Option<&[u8]> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        let start = pos + 8;
        if id == b"data" {
            let end = start.saturating_add(size).min(bytes.len());
            return Some(&bytes[start..end]);
        }
        // Chunks are word aligned: an odd size carries one padding byte.
        pos = start.saturating_add(size).saturating_add(size & 1);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::pcm_payload;

    fn wav_with(chunks: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(b"WAVE");
        for (id, data) in chunks {
            body.extend_from_slice(*id);
            body.extend_from_slice(&(data.len() as u32).to_le_bytes());
            body.extend_from_slice(data);
            if data.len() % 2 == 1 {
                body.push(0);
            }
        }
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&body);
        out
    }

    #[test]
    fn canonical_forty_four_byte_header_works() {
        let wav = wav_with(&[(b"fmt ", &[0u8; 16]), (b"data", &[1, 2, 3, 4])]);
        assert_eq!(pcm_payload(&wav), Some(&[1u8, 2, 3, 4][..]));
    }

    #[test]
    fn ffmpeg_list_chunk_is_skipped() {
        // The real Bridge output: fmt(16), LIST(26), then data.
        let wav = wav_with(&[
            (b"fmt ", &[0u8; 16]),
            (b"LIST", &[b'I'; 26]),
            (b"data", &[9, 8, 7, 6, 5]),
        ]);
        assert_eq!(pcm_payload(&wav), Some(&[9u8, 8, 7, 6, 5][..]));
    }

    #[test]
    fn odd_sized_chunk_is_word_aligned() {
        let wav = wav_with(&[(b"fmt ", &[0u8; 16]), (b"fact", &[1, 2, 3]), (b"data", &[4, 4])]);
        assert_eq!(pcm_payload(&wav), Some(&[4u8, 4][..]));
    }

    #[test]
    fn rejects_non_wave_and_missing_data() {
        assert_eq!(pcm_payload(b"not a wave file"), None);
        let wav = wav_with(&[(b"fmt ", &[0u8; 16])]);
        assert_eq!(pcm_payload(&wav), None);
        assert_eq!(pcm_payload(&[]), None);
    }

    #[test]
    fn truncated_data_chunk_is_clamped() {
        let mut wav = wav_with(&[(b"fmt ", &[0u8; 16]), (b"data", &[1, 2, 3, 4])]);
        wav.truncate(wav.len() - 2);
        assert_eq!(pcm_payload(&wav), Some(&[1u8, 2][..]));
    }
}
