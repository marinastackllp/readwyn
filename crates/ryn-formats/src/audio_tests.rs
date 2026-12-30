use std::ops::Range;

use ryn_fixtures::narration::{self, Audio, Voice};

use super::*;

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

/// The MP3 file of the first two parts of chapter 2, with a tag that gives their length.
fn short_mp3() -> Vec<u8> {
    const FRAMES: Range<usize> = 21..25;
    const DELAY_AND_PADDING: Range<usize> = 154..157;
    const CHECKSUM: Range<usize> = 167..169;
    let file = narration::tone_file(Audio::Mp3, 1).unwrap();
    let end = samples_in(chapter2()[1].2);
    let count = (end + 2 * 576).div_ceil(576);
    let mut at = 0;
    // The frame of the tag is before the frames of the audio.
    for _ in 0..=count {
        let kbit = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80][usize::from(file[at + 2] >> 4)];
        at += 72_000 * kbit / 22_050 + usize::from(file[at + 2] >> 1 & 1);
    }
    let mut short = file[..at].to_vec();
    let padding = count * 576 - 576 - end;
    short[FRAMES].copy_from_slice(&(count as u32).to_be_bytes());
    short[DELAY_AND_PADDING].copy_from_slice(&(576 << 12 | padding as u32).to_be_bytes()[1..]);
    // A decoder does not check a checksum of 0.
    short[CHECKSUM].fill(0);
    short
}

/// The count of the samples of the MP3 file in this time.
fn samples_in(ms: u64) -> usize {
    ms as usize * 22_050 / 1_000
}

/// `samples` start with the first two parts of chapter 2.
fn assert_parts_sound(samples: &[f32]) {
    for (index, begin, end, _) in chapter2().into_iter().take(2) {
        let quarter = (end - begin) / 4;
        let middle = samples_in(begin + quarter)..samples_in(begin + 2 * quarter);
        assert!(rms(&samples[middle]) > 0.1, "{index}");
    }
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt()
}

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
        let parts = chapter2();
        for (index, begin, end, chars) in [parts[0], parts[parts.len() - 1]] {
            let pcm = clip(&bytes, begin, Some(end)).unwrap();
            assert_eq!(pcm.rate, rate, "{audio:?}");
            // The file can end up to 1 ms before the clip of the last part.
            let expected = (end - begin) as f64 * f64::from(rate) / 1_000.0;
            let ms = f64::from(rate) / 1_000.0;
            assert!(
                (pcm.samples.len() as f64 - expected).abs() <= ms + 1.0,
                "{audio:?} {index}: {} for {expected}",
                pcm.samples.len()
            );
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
fn a_clip_without_an_end_runs_to_the_end_of_the_file() {
    let parts = chapter2();
    let aac = narration::tone_file(Audio::Aac, 1).unwrap();
    for (audio, file, (_, begin, end, _)) in [
        (Audio::Aac, aac, parts[parts.len() - 1]),
        (Audio::Mp3, &short_mp3(), parts[1]),
    ] {
        let open = clip(&Arc::from(file), begin, None).unwrap();
        let expected = (end - begin) * u64::from(open.rate) / 1_000;
        let ms = u64::from(open.rate) / 1_000;
        assert!(
            (open.samples.len() as u64).abs_diff(expected) <= ms + 1,
            "{audio:?}: {} for {expected}",
            open.samples.len()
        );
    }
}

#[test]
fn a_clip_after_the_end_of_the_file_is_empty() {
    let aac = narration::tone_file(Audio::Aac, 1).unwrap();
    for (audio, file) in [(Audio::Aac, aac), (Audio::Mp3, &short_mp3())] {
        let after = chapter2().last().unwrap().2 + 5_000;
        let pcm = clip(&Arc::from(file), after, Some(after + 1_000)).unwrap();
        assert!(pcm.samples.is_empty(), "{audio:?}");
    }
}

#[test]
fn a_wave_file_of_two_channels_plays_as_one_channel() {
    let mut data = Vec::new();
    for k in 0..1_000i16 {
        data.extend((k * 8).to_le_bytes());
        data.extend(0i16.to_le_bytes());
    }
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + data.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    wav.extend(1_000u32.to_le_bytes());
    wav.extend(4_000u32.to_le_bytes());
    wav.extend(b"\x04\0\x10\0data");
    wav.extend((data.len() as u32).to_le_bytes());
    wav.extend(data);
    let bytes: Arc<[u8]> = Arc::from(wav);
    check(&bytes).unwrap();
    let pcm = clip(&bytes, 100, Some(400)).unwrap();
    assert_eq!(pcm.rate, 1_000);
    // The mean of the left channel, k x 8 / 32,768, and of the silent right one.
    let expected: Vec<f32> = (100..400).map(|k| k as f32 / 8_192.0).collect();
    assert_eq!(pcm.samples, expected);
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
    for (audio, whole, all) in [
        (
            Audio::Aac,
            narration::tone_file(Audio::Aac, 1).unwrap(),
            chapter2().last().unwrap().2 as usize * 12,
        ),
        (Audio::Mp3, &short_mp3(), samples_in(chapter2()[1].2)),
    ] {
        for cut in [10, 200, 2_000, whole.len() / 2] {
            let bytes: Arc<[u8]> = Arc::from(&whole[..cut]);
            if let Ok(pcm) = clip(&bytes, 0, None) {
                assert!(
                    pcm.samples.len() <= all * cut * 11 / 10 / whole.len() + 2_304,
                    "{audio:?} {cut}: {} of {all}",
                    pcm.samples.len()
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

fn atom(kind: &[u8; 4], parts: &[&[u8]]) -> Vec<u8> {
    let content = parts.concat();
    let mut out = (content.len() as u32 + 8).to_be_bytes().to_vec();
    out.extend(kind);
    out.extend(content);
    out
}

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_be_bytes()).collect()
}

fn track(id: u32, handler: &[u8; 4], stsd: &[u8]) -> Vec<u8> {
    let table = atom(
        b"stbl",
        &[
            stsd,
            &atom(b"stts", &[&words(&[0, 0])]),
            &atom(b"stsc", &[&words(&[0, 0])]),
            &atom(b"stsz", &[&words(&[0, 0, 0])]),
            &atom(b"stco", &[&words(&[0, 0])]),
        ],
    );
    let media = atom(
        b"mdia",
        &[
            &atom(b"mdhd", &[&words(&[0, 0, 0, 12_000, 0, 0])]),
            &atom(b"hdlr", &[&words(&[0, 0]), handler, &words(&[0, 0, 0])]),
            &atom(b"minf", &[&table]),
        ],
    );
    let header = atom(b"tkhd", &[&words(&[0, 0, 0, id]), &[0; 64]]);
    atom(b"trak", &[&header, &media])
}

fn mp4_with_samples_of_a_text_track(count: u32, data: usize) -> Vec<u8> {
    let whole = narration::tone_file(Audio::Aac, 1).unwrap();
    let at = whole.windows(4).position(|w| w == b"stsd").unwrap() - 4;
    let len = u32::from_be_bytes(whole[at..at + 4].try_into().unwrap()) as usize;
    let text = atom(b"stsd", &[&words(&[0, 1]), &atom(b"none", &[&[0; 8]])]);
    let extends = |id| atom(b"trex", &[&words(&[0, id, 1, 0, 0, 0])]);
    let movie = atom(
        b"moov",
        &[
            &atom(b"mvhd", &[&words(&[0, 0, 0, 1_000, 0]), &[0; 80]]),
            &track(1, b"text", &text),
            &track(2, b"soun", &whole[at..at + len]),
            &atom(b"mvex", &[&extends(1), &extends(2)]),
        ],
    );
    let run = |id, count| {
        atom(
            b"traf",
            &[
                &atom(b"tfhd", &[&words(&[0, id])]),
                &atom(b"trun", &[&words(&[0, count])]),
            ],
        )
    };
    let fragment = atom(
        b"moof",
        &[
            &atom(b"mfhd", &[&words(&[0, 1])]),
            &run(1, count),
            &run(2, 1),
        ],
    );
    [
        atom(b"ftyp", &[b"isom", &words(&[0])]),
        movie,
        fragment,
        atom(b"mdat", &[&vec![0; data]]),
    ]
    .concat()
}

#[test]
fn a_file_with_endless_samples_of_another_track_gives_an_error() {
    let few: Arc<[u8]> = Arc::from(mp4_with_samples_of_a_text_track(1_000, 1_000));
    assert_eq!(check(&few), Ok(()));
    for (count, data, limit) in [
        (u32::MAX, 16, "more samples than it has bytes"),
        (9_000, 10_000, "too many packets hold no audio"),
    ] {
        let endless: Arc<[u8]> = Arc::from(mp4_with_samples_of_a_text_track(count, data));
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || sender.send(check(&endless)));
        let checked = receiver.recv_timeout(std::time::Duration::from_secs(20));
        assert!(
            matches!(&checked, Ok(Err(e)) if e.contains(limit)),
            "{count}: {checked:?}"
        );
    }
}

#[test]
fn each_part_of_a_joined_mp3_plays() {
    let file = &short_mp3()[..];
    let joined: Arc<[u8]> = Arc::from([file, file].concat());
    let length = chapter2()[1].2;
    let pcm = clip(&joined, length, Some(2 * length)).unwrap();
    assert!(
        pcm.samples.len().abs_diff(samples_in(length)) <= 23,
        "{} for {length} ms",
        pcm.samples.len()
    );
    assert_parts_sound(&pcm.samples);
}

#[test]
fn an_mp3_of_a_variable_bit_rate_without_its_length_plays_to_its_end() {
    // The first frame holds only the tag with the length.
    let bare: Arc<[u8]> = Arc::from(&short_mp3()[208..]);
    let end = chapter2()[1].2;
    let pcm = clip(&bare, 0, None).unwrap();
    assert!(
        pcm.samples.len() >= samples_in(end),
        "{} for {end} ms",
        pcm.samples.len()
    );
    assert_parts_sound(&pcm.samples);
    let pcm = clip(&bare, end - 1_000, Some(end)).unwrap();
    assert!(rms(&pcm.samples[..samples_in(500)]) > 0.1);
}
