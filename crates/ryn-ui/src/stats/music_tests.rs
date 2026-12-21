use super::*;

/// A track of `frames` frames at 1,000 Hz whose every sample is 1.
fn ones(frames: usize) -> Arc<Track> {
    Arc::new(Track {
        frames: vec![[1.0, 1.0]; frames],
        rate: 1_000,
    })
}

/// A deck with `track` on a stereo device of 1,000 Hz.
fn deck(track: Arc<Track>) -> Deck {
    let mut deck = Deck::default();
    deck.load(track, 1_000);
    deck
}

/// The stereo frames of `seconds` of the device.
fn play(deck: &mut Deck, seconds: f32) -> Vec<f32> {
    let mut out = vec![0.0; (seconds * 1_000.0) as usize * 2];
    deck.fill(&mut out, 2);
    out
}

fn last(out: &[f32]) -> f32 {
    out.last().copied().unwrap_or(f32::NAN)
}

/// The decoded track has the length of the downloaded file: a new file without the LAME
/// tag (the delay and the padding of the encoder) gets a gap at its loop.
#[test]
fn the_track_decodes_to_a_loop_of_108_seconds() {
    let track = decode(TRACK).expect("the track of the app decodes");
    assert_eq!(track.rate, 24_000);
    let seconds = track.frames.len() as f32 / track.rate as f32;
    assert!(
        (108.55..108.59).contains(&seconds),
        "the loop is 108.567 s long, as the downloaded file, without the delay and the padding of the encoder: {seconds} s"
    );
    let loudest = track
        .frames
        .iter()
        .flatten()
        .fold(0.0_f32, |a, s| a.max(s.abs()));
    assert!(loudest > 0.1, "the track is not silent: {loudest}");
}

#[test]
fn the_music_fades_in_and_pauses_at_its_place() {
    let mut deck = deck(ones(10_000));
    assert_eq!(
        last(&play(&mut deck, 1.0)),
        0.0,
        "the deck waits for the story"
    );

    deck.set(Music::Plays);
    let out = play(&mut deck, 1.0);
    assert!(out[0] < 0.01, "the music fades in: {}", out[0]);
    assert!((last(&out) - VOLUME).abs() < 1e-4, "{}", last(&out));

    deck.set(Music::Paused);
    let out = play(&mut deck, 1.0);
    assert_eq!(last(&out), 0.0, "a pause fades the music out quickly");
    let place = deck.place();
    play(&mut deck, 5.0);
    assert_eq!(deck.place(), place, "a paused track keeps its place");
}

#[test]
fn the_music_fades_out_when_the_story_closes() {
    let mut deck = deck(ones(10_000));
    deck.set(Music::Plays);
    play(&mut deck, 1.0);
    assert!(!deck.silent());

    deck.close();
    let out = play(&mut deck, 0.5);
    assert!(
        (0.2..0.3).contains(&last(&out)),
        "the close fades out slower than a pause: {}",
        last(&out)
    );
    assert!(!deck.silent());
    let out = play(&mut deck, 0.6);
    assert_eq!(last(&out), 0.0, "the close ends in silence");
    assert!(deck.silent());

    deck.set(Music::Plays);
    assert_eq!(
        last(&play(&mut deck, 1.0)),
        0.0,
        "a closed deck does not play again"
    );
}

#[test]
fn the_music_loops() {
    let mut deck = deck(ones(100));
    deck.set(Music::Plays);
    let out = play(&mut deck, 2.5);
    assert!(deck.place() < 100.0, "the place goes back to the start");
    assert!(
        (last(&out) - VOLUME).abs() < 1e-4,
        "the music goes on after the end"
    );
}

#[test]
fn a_mono_device_gets_the_mean_of_the_two_sides() {
    let mut deck = Deck::default();
    deck.load(
        Arc::new(Track {
            frames: vec![[1.0, 0.0]; 5_000],
            rate: 1_000,
        }),
        1_000,
    );
    deck.set(Music::Plays);
    let mut out = vec![0.0; 2_000];
    deck.fill(&mut out, 1);
    assert!((last(&out) - VOLUME / 2.0).abs() < 1e-4, "{}", last(&out));
}
