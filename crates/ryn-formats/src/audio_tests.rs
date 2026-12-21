use ryn_fixtures::narration::{self, Audio, Voice};
use ryn_parse::wav::Wav;

use super::*;

/// The clips of chapter 2 of the sample book read by the tone: the ID of each part with its
/// start and end in milliseconds, and the global index of each part (its tone).
fn chapter2() -> Vec<(usize, u64, u64, usize)> {
    let parts = narration::parts();
    let clips = narration::clips(&Voice::Tone).unwrap();
    clips[1]
        .iter()
        .map(|(id, begin, end)| {
            let index = parts.iter().position(|p| p.id == *id).unwrap();
            (index, *begin, *end, parts[index].text.chars().count())
        })
        .collect()
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt()
}

/// The time in milliseconds after which the clip stays below the level of the silence.
fn sound_ends(pcm: &Pcm) -> u64 {
    let last = pcm
        .samples
        .iter()
        .rposition(|v| v.abs() > 0.02)
        .unwrap_or(0);
    last as u64 * 1_000 / u64::from(pcm.rate)
}

#[test]
fn a_clip_of_aac_or_mp3_is_its_part_of_the_narration() {
    for (audio, rate) in [(Audio::Aac, 12_000), (Audio::Mp3, 22_050)] {
        let bytes: Arc<[u8]> = Arc::from(narration::tone_file(audio, 1).unwrap());
        check(&bytes).unwrap();
        for (index, begin, end, chars) in chapter2() {
            let pcm = clip(&bytes, begin, Some(end)).unwrap();
            assert_eq!(pcm.rate, rate, "{audio:?}");
            // The clip has the frames of its time, to a frame. The clip of the last part ends
            // with the file, which can end up to 1 ms before the time of the clip.
            let expected = (end - begin) as f64 * f64::from(rate) / 1_000.0;
            let ms = f64::from(rate) / 1_000.0;
            assert!(
                (pcm.samples.len() as f64 - expected).abs() <= ms + 1.0,
                "{audio:?} {index}: {} for {expected}",
                pcm.samples.len()
            );
            // The tone of the part, then the silence after it (0.35 s). The tone ends where
            // the WAVE file ends it, to 30 ms: the decoder takes off the delay of the
            // encoder.
            let tone = (chars as f64 * 0.06).max(0.6);
            let ends = sound_ends(&pcm);
            assert!(
                (ends as f64 - tone * 1_000.0).abs() < 30.0,
                "{audio:?} {index}: the sound ends at {ends} ms, the tone at {tone} s"
            );
            let middle = pcm.samples.len() / 4..pcm.samples.len() / 2;
            assert!(rms(&pcm.samples[middle]) > 0.1, "{audio:?} {index}");
            let gap =
                pcm.samples.len() - (rate as usize / 5)..pcm.samples.len() - rate as usize / 50;
            assert!(rms(&pcm.samples[gap]) < 0.01, "{audio:?} {index}");
        }
    }
}

#[test]
fn a_clip_without_an_end_runs_to_the_end_of_the_file_and_a_clip_after_the_end_is_empty() {
    for audio in [Audio::Aac, Audio::Mp3] {
        let bytes: Arc<[u8]> = Arc::from(narration::tone_file(audio, 1).unwrap());
        let (_, begin, end, _) = *chapter2().last().unwrap();
        let open = clip(&bytes, begin, None).unwrap();
        let closed = clip(&bytes, begin, Some(end)).unwrap();
        assert!(
            open.samples.len().abs_diff(closed.samples.len()) <= 2,
            "{audio:?}: {} and {}",
            open.samples.len(),
            closed.samples.len()
        );
        let after = clip(&bytes, end + 5_000, Some(end + 6_000)).unwrap();
        assert!(after.samples.is_empty(), "{audio:?}");
    }
}

#[test]
fn a_wave_file_plays_as_the_wave_reader_reads_it() {
    let files = narration::files(&Voice::Tone).unwrap();
    let (_, wav) = files
        .iter()
        .find(|(path, _)| path == "OEBPS/audio/chapter2.wav")
        .unwrap();
    let bytes: Arc<[u8]> = Arc::from(wav.as_slice());
    check(&bytes).unwrap();
    let pcm = clip(&bytes, 1_000, Some(2_500)).unwrap();
    let parsed = Wav::parse(wav).unwrap();
    assert_eq!(pcm.rate, parsed.rate());
    assert_eq!(pcm.samples, parsed.clip(1_000, Some(2_500)));
}

#[test]
fn bytes_that_are_not_audio_or_are_cut_give_an_error_or_less_audio() {
    for bytes in [
        &b""[..],
        b"ID3\x04\0\0\0\0\0\0",
        b"RIFF\0\0\0\0WAVEfmt ",
        b"\0\0\0\x18ftypM4A \0\0\0\0M4A mp42isom\0\0\0\0",
        &[0xFF; 4_096],
    ] {
        let bytes: Arc<[u8]> = Arc::from(bytes);
        assert!(check(&bytes).is_err(), "{bytes:?}");
        assert!(clip(&bytes, 0, None).is_err(), "{bytes:?}");
    }
    // A file cut in the middle: an error, or the audio up to the cut. Never a panic.
    for audio in [Audio::Aac, Audio::Mp3] {
        let whole = narration::tone_file(audio, 1).unwrap();
        for cut in [10, 200, 2_000, whole.len() / 2] {
            let bytes: Arc<[u8]> = Arc::from(&whole[..cut]);
            if let Ok(pcm) = clip(&bytes, 0, None) {
                assert!(
                    pcm.samples.len() < 26 * pcm.rate as usize,
                    "{audio:?} {cut}"
                );
                assert!(pcm.samples.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
            }
        }
    }
}

#[test]
fn a_rate_or_a_count_of_channels_out_of_the_limits_does_not_play() {
    assert!(limits(22_050, 1).is_ok());
    assert!(limits(MAX_RATE, MAX_CHANNELS).is_ok());
    assert!(limits(0, 1).is_err());
    assert!(limits(MAX_RATE + 1, 1).is_err());
    assert!(limits(44_100, 0).is_err());
    assert!(limits(44_100, MAX_CHANNELS + 1).is_err());
}
