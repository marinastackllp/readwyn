use super::*;

fn file(tag: u16, channels: u16, rate: u32, bits: u16, data: &[u8], extra: &[u8]) -> Vec<u8> {
    let mut fmt = Vec::new();
    fmt.extend(tag.to_le_bytes());
    fmt.extend(channels.to_le_bytes());
    fmt.extend(rate.to_le_bytes());
    let align = channels * bits / 8;
    fmt.extend((rate * u32::from(align)).to_le_bytes());
    fmt.extend(align.to_le_bytes());
    fmt.extend(bits.to_le_bytes());
    let mut body = b"WAVE".to_vec();
    body.extend(b"fmt ");
    body.extend((fmt.len() as u32).to_le_bytes());
    body.extend(&fmt);
    body.extend(extra);
    body.extend(b"data");
    body.extend((data.len() as u32).to_le_bytes());
    body.extend(data);
    let mut out = b"RIFF".to_vec();
    out.extend((body.len() as u32).to_le_bytes());
    out.extend(body);
    out
}

fn pcm16(samples: &[i16]) -> Vec<u8> {
    samples.iter().flat_map(|s| s.to_le_bytes()).collect()
}

#[test]
fn a_16_bit_mono_file_gives_its_samples_and_its_rate() {
    let bytes = file(1, 1, 8_000, 16, &pcm16(&[0, 16_384, -16_384, 32_767]), &[]);
    let wav = Wav::parse(&bytes).unwrap();
    assert_eq!(wav.rate(), 8_000);
    assert_eq!(wav.frames(), 4);
    let all = wav.clip(0, None);
    assert_eq!(all.len(), 4);
    assert!((all[1] - 0.5).abs() < 1e-4);
    assert!((all[2] + 0.5).abs() < 1e-4);
}

#[test]
fn a_clip_gives_the_frames_of_its_times() {
    let samples: Vec<i16> = (0..3_000).map(|i| i as i16).collect();
    let bytes = file(1, 1, 1_000, 16, &pcm16(&samples), &[]);
    let wav = Wav::parse(&bytes).unwrap();
    let clip = wav.clip(1_000, Some(1_250));
    assert_eq!(clip.len(), 250);
    assert!((clip[0] - 1_000.0 / 32_768.0).abs() < 1e-6);
    assert_eq!(wav.clip(2_900, Some(4_000)).len(), 100);
    assert_eq!(wav.clip(5_000, None).len(), 0);
    assert_eq!(wav.clip(2_000, None).len(), 1_000);
}

#[test]
fn stereo_becomes_mono() {
    let bytes = file(1, 2, 8_000, 16, &pcm16(&[16_384, 0, -16_384, -16_384]), &[]);
    let clip = Wav::parse(&bytes).unwrap().clip(0, None);
    assert_eq!(clip.len(), 2);
    assert!((clip[0] - 0.25).abs() < 1e-4);
    assert!((clip[1] + 0.5).abs() < 1e-4);
}

#[test]
fn eight_24_and_32_bit_and_float_and_extensible_files_read() {
    let eight = file(1, 1, 8_000, 8, &[128, 192, 0], &[]);
    let clip = Wav::parse(&eight).unwrap().clip(0, None);
    assert_eq!(clip.len(), 3);
    assert!(clip[0].abs() < 1e-6 && (clip[1] - 0.5).abs() < 1e-2 && (clip[2] + 1.0).abs() < 1e-6);

    let mut data = Vec::new();
    data.extend(&0x40_0000i32.to_le_bytes()[..3]);
    let clip = Wav::parse(&file(1, 1, 8_000, 24, &data, &[]))
        .unwrap()
        .clip(0, None);
    assert!((clip[0] - 0.5).abs() < 1e-6);

    let clip = Wav::parse(&file(1, 1, 8_000, 32, &0x4000_0000i32.to_le_bytes(), &[]))
        .unwrap()
        .clip(0, None);
    assert!((clip[0] - 0.5).abs() < 1e-6);

    let clip = Wav::parse(&file(3, 1, 8_000, 32, &0.25f32.to_le_bytes(), &[]))
        .unwrap()
        .clip(0, None);
    assert!((clip[0] - 0.25).abs() < 1e-6);

    let mut bytes = file(0xFFFE, 1, 8_000, 16, &pcm16(&[16_384]), &[]);
    let fmt_at = 12;
    let mut fmt = bytes[fmt_at + 8..fmt_at + 8 + 16].to_vec();
    fmt.extend(22u16.to_le_bytes());
    fmt.extend(16u16.to_le_bytes());
    fmt.extend(4u32.to_le_bytes());
    fmt.extend(1u16.to_le_bytes());
    fmt.extend([0u8; 14]);
    let mut out = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
    out.extend((fmt.len() as u32).to_le_bytes());
    out.extend(&fmt);
    out.extend(&bytes[fmt_at + 8 + 16..]);
    bytes = out;
    let clip = Wav::parse(&bytes).unwrap().clip(0, None);
    assert!((clip[0] - 0.5).abs() < 1e-4);
}

#[test]
fn other_chunks_and_an_odd_chunk_with_its_pad_byte_are_skipped() {
    let extra = [b"LIST".as_slice(), &3u32.to_le_bytes(), b"abc", &[0]].concat();
    let bytes = file(1, 1, 8_000, 16, &pcm16(&[16_384]), &extra);
    let clip = Wav::parse(&bytes).unwrap().clip(0, None);
    assert_eq!(clip.len(), 1);
}

#[test]
fn a_data_size_past_the_end_of_the_file_is_cut_to_the_file() {
    // A streamed file gives 0xFFFFFFFF as the size of its data.
    let mut bytes = file(1, 1, 8_000, 16, &pcm16(&[1, 2, 3]), &[]);
    let at = bytes.len() - 6 - 4;
    bytes[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(Wav::parse(&bytes).unwrap().frames(), 3);
    bytes.push(7);
    assert_eq!(Wav::parse(&bytes).unwrap().frames(), 3);
}

#[test]
fn a_file_that_is_not_pcm_wave_gives_an_error() {
    let good = file(1, 1, 8_000, 16, &pcm16(&[1]), &[]);
    assert!(Wav::parse(b"").is_err());
    for (at, other) in [(0, b"RIFX"), (8, b"AVI ")] {
        let mut bytes = good.clone();
        bytes[at..at + 4].copy_from_slice(other);
        assert!(Wav::parse(&bytes).is_err(), "{other:?}");
    }
    assert!(Wav::parse(&good[..20]).is_err());
    assert!(Wav::parse(&file(0x55, 1, 8_000, 16, &[0; 4], &[])).is_err());
    assert!(Wav::parse(&file(1, 0, 8_000, 16, &[0; 4], &[])).is_err());
    assert!(Wav::parse(&file(1, 1, 0, 16, &[0; 4], &[])).is_err());
    assert!(Wav::parse(&file(1, 1, 8_000, 12, &[0; 4], &[])).is_err());
    assert!(Wav::parse(&file(1, 1, 8_000, 16, &[0; 4], &[])).is_ok());
    let no_data = &good[..good.len() - 10];
    assert!(Wav::parse(no_data).is_err());
}

#[test]
fn sec_a_clip_gives_at_most_max_clip_seconds() {
    let frames = (MAX_CLIP_SECONDS as usize + 10) * 8;
    let bytes = file(1, 1, 8, 16, &pcm16(&vec![1; frames]), &[]);
    let wav = Wav::parse(&bytes).unwrap();
    assert_eq!(wav.clip(0, None).len(), MAX_CLIP_SECONDS as usize * 8);
}

#[test]
fn sec_a_file_of_many_small_chunks_stops_at_the_chunk_limit() {
    let read = |junk: usize| {
        let extra = b"junk\0\0\0\0".repeat(junk);
        Wav::parse(&file(1, 1, 8_000, 16, &pcm16(&[1]), &extra)).map(|wav| wav.frames())
    };
    // The format and the data are two of the 1,000 chunks.
    assert_eq!(read(998), Ok(1));
    assert!(read(999).is_err());
}
