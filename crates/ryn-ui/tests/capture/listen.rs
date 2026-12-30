use ryn_api::*;

const SPOKEN: &str = "Not that this inward amazement of Dorothea’s was anything very exceptional: many souls in their young nudity are tumbled out among incongruities and left to “find their feet” among them, while their elders go about their business.";

const NATURAL: u64 = 100_361_333;
const STANDARD: u64 = 64_091_303;
const MB: u64 = 1_000_000;

pub fn is_reader_screen(screen: &str) -> bool {
    screen.starts_with("reader-listen")
        || screen.starts_with("reader-narration")
        || screen == "reader-voice-picker"
}

pub fn is_book_screen(screen: &str) -> bool {
    screen.starts_with("book-audiobook")
}

fn american() -> String {
    ryn_text::text!("core-accent-american").to_owned()
}

fn british() -> String {
    ryn_text::text!("core-accent-british").to_owned()
}

fn voice(id: &str, name: &str, tag: &str, accent: String, ready: bool) -> VoiceOption {
    let natural = id.starts_with("natural");
    VoiceOption {
        id: id.into(),
        name: name.into(),
        tag: tag.into(),
        accent,
        quality: if natural {
            VoiceQuality::Natural
        } else {
            VoiceQuality::Standard
        },
        pack: if natural { "natural".into() } else { id.into() },
        ready,
        prepares_ahead: id == "natural-fable",
        min_words: 0,
    }
}

pub fn heart() -> VoiceOption {
    voice("natural-heart", "Heart", "en-US", american(), true)
}

fn english_voices() -> Vec<VoiceOption> {
    vec![
        heart(),
        voice("natural-bella", "Bella", "en-US", american(), true),
        voice("natural-michael", "Michael", "en-US", american(), true),
        voice("natural-emma", "Emma", "en-GB", british(), true),
        voice("natural-george", "George", "en-GB", british(), true),
        voice("natural-fable", "Fable", "en-GB", british(), true),
        voice("standard-joe", "Joe", "en-US", american(), false),
        voice("standard-kathleen", "Kathleen", "en-US", american(), false),
        voice("standard-cori", "Cori", "en-GB", british(), true),
        voice("standard-jenny", "Jenny (Dioco)", "en-GB", british(), true),
    ]
}

fn pack(
    id: &str,
    quality: VoiceQuality,
    languages: &[&str],
    size: u64,
    state: DictionaryState,
) -> VoicePack {
    VoicePack {
        id: id.into(),
        quality,
        languages: languages.iter().map(|l| (*l).to_owned()).collect(),
        size,
        state,
        kept: 0,
    }
}

fn natural(state: DictionaryState) -> VoicePack {
    pack(
        "natural",
        VoiceQuality::Natural,
        &["en", "es", "fr", "pt", "it"],
        NATURAL,
        state,
    )
}

fn downloading(done: u64, total: u64, seconds_left: u64) -> DictionaryState {
    DictionaryState::Downloading {
        done,
        total: Some(total),
        seconds_left: Some(seconds_left),
    }
}

fn standard(id: &str, state: DictionaryState) -> VoicePack {
    pack(id, VoiceQuality::Standard, &["en"], STANDARD, state)
}

pub fn speak_settings(screen: &str) -> SpeakSettings {
    let natural_downloads = screen == "settings-speak-picker-downloading";
    let nothing_ready = screen == "reader-voice-picker";
    let mut english = english_voices();
    let mut english_voice = heart();
    if nothing_ready {
        for voice in &mut english {
            voice.ready = false;
        }
    }
    let ready_unless = |no: bool| {
        if no {
            DictionaryState::NotDownloaded
        } else {
            DictionaryState::Ready
        }
    };
    if natural_downloads {
        for voice in &mut english {
            if voice.quality == VoiceQuality::Natural {
                voice.ready = false;
            }
        }
        english_voice = voice("standard-cori", "Cori", "en-GB", british(), true);
    }
    let dora = VoiceOption {
        id: "natural-dora-es".into(),
        name: "Dora".into(),
        tag: "es-ES".into(),
        accent: ryn_text::text!("core-accent-spanish").into(),
        ..heart()
    };
    let other = |language: &str, id: &str, name: &str, tag: &str, size: u64, state| {
        let pack_id = format!("natural-{language}");
        SpeakLanguage {
            language: language.into(),
            voice: None,
            chosen: false,
            voices: vec![VoiceOption {
                id: id.into(),
                name: name.into(),
                tag: tag.into(),
                accent: name.into(),
                pack: pack_id.clone(),
                ready: false,
                ..heart()
            }],
            offer: Some(pack(
                &pack_id,
                VoiceQuality::Natural,
                &[language],
                size,
                state,
            )),
        }
    };
    SpeakSettings {
        languages: vec![
            SpeakLanguage {
                language: "en".into(),
                voice: (!nothing_ready).then_some(english_voice),
                chosen: true,
                voices: english,
                offer: None,
            },
            SpeakLanguage {
                language: "es".into(),
                voice: Some(dora.clone()),
                chosen: false,
                voices: vec![dora],
                offer: None,
            },
            SpeakLanguage {
                language: "nl".into(),
                voice: None,
                chosen: false,
                voices: vec![VoiceOption {
                    id: "standard-pim".into(),
                    name: "Pim".into(),
                    tag: "nl-NL".into(),
                    accent: ryn_text::text!("core-accent-dutch").into(),
                    quality: VoiceQuality::Standard,
                    pack: "standard-pim".into(),
                    ready: false,
                    ..heart()
                }],
                offer: Some(pack(
                    "standard-pim",
                    VoiceQuality::Standard,
                    &["nl"],
                    STANDARD,
                    downloading(40 * MB, STANDARD, 60),
                )),
            },
            other(
                "de",
                "natural-de-anna",
                "Anna",
                "de-DE",
                160 * MB,
                DictionaryState::NotDownloaded,
            ),
            SpeakLanguage {
                language: "ja".into(),
                voice: None,
                chosen: false,
                voices: Vec::new(),
                offer: None,
            },
        ],
        packs: vec![
            natural(if natural_downloads {
                downloading(38 * MB, NATURAL, 60)
            } else {
                ready_unless(nothing_ready)
            }),
            standard("standard-joe", DictionaryState::NotDownloaded),
            standard(
                "standard-kathleen",
                if nothing_ready {
                    DictionaryState::NotDownloaded
                } else {
                    downloading(20 * MB, STANDARD, 30)
                },
            ),
            standard("standard-cori", ready_unless(nothing_ready)),
            standard("standard-jenny", ready_unless(nothing_ready)),
        ],
        credits: vec![VoiceCredit {
            voices: vec!["Cori".into()],
            source: ryn_text::text!("tts-credit-hifi").into(),
            licence: "CC BY 4.0".into(),
            licence_url: "https://creativecommons.org/licenses/by/4.0/".into(),
        }],
    }
}

pub fn ready_voices() -> Vec<VoiceOption> {
    english_voices().into_iter().filter(|v| v.ready).collect()
}

pub fn audiobook(screen: &str) -> AudiobookState {
    match screen {
        "book-audiobook-creating" => AudiobookState::Creating {
            percent: 34,
            seconds_left: Some(5 * 3600),
            voice_id: String::new(),
            voice: None,
            automatic: false,
        },
        "book-audiobook-ready" => AudiobookState::Ready {
            bytes: 290 * MB,
            voice: "Heart".into(),
            voice_id: "natural-heart".into(),
            book_voice: None,
            automatic: false,
        },
        _ => AudiobookState::None {
            voice: Some(heart()),
            voices: ready_voices(),
            automatic: false,
            kept: (screen == "book-audiobook-stopped").then_some(12),
        },
    }
}

fn spoken_range(chapter: &RenderChapter) -> (u32, u32) {
    let shown = chapter.highlights.first().map_or(u32::MAX, |h| h.start);
    let start = chapter
        .blocks
        .iter()
        .filter_map(|block| match block {
            RenderBlock::Text(text) => text.inlines.iter().find_map(|inline| match inline {
                Inline::Text(run) if run.text.starts_with(SPOKEN) => Some(run.start),
                _ => None,
            }),
            _ => None,
        })
        .take_while(|start| *start < shown)
        .last()
        .expect("the spoken paragraph");
    (start, start + SPOKEN.chars().count() as u32)
}

pub fn set_reader(
    screen: &str,
    chapter: &RenderChapter,
    r: &mut ryn_ui::reader::ReaderView,
    cx: &mut gpui::Context<ryn_ui::reader::ReaderView>,
) {
    use ryn_view::listen::reader::ListenOffer;
    let listen = &mut r.model.listen;
    listen.open = true;
    listen.language = "en".into();
    listen.voices = ready_voices();
    match screen {
        "reader-listen-offer" | "reader-voice-picker" => {
            listen.offer = Some(ListenOffer::Download(natural(
                DictionaryState::NotDownloaded,
            )));
            if screen == "reader-voice-picker" {
                r.open_voice_picker(cx);
            }
        }
        "reader-listen-offer-downloading" => {
            listen.offer = Some(ListenOffer::Download(natural(downloading(
                40 * MB,
                NATURAL,
                60,
            ))));
        }
        "reader-narration" | "reader-narration-voice" => {
            let (start, end) = spoken_range(chapter);
            listen.state = ListenState {
                status: ListenStatus::Playing,
                chapter: chapter.index,
                start,
                end,
                word: Some(start..end),
                narration: true,
                narrated: true,
                speed: 1.0,
                chapter_seconds_left: Some(2 * 60 + 10),
                ..ListenState::default()
            };
            listen.followed = Some((chapter.index, start..end));
            if screen == "reader-narration-voice" {
                r.popovers.listen_menu = Some(ryn_ui::reader::ListenMenu::Voice);
            }
        }
        _ => {
            let (start, end) = spoken_range(chapter);
            let at = if screen == "reader-listening-away" {
                chapter.index + 5
            } else {
                chapter.index
            };
            let preparing = screen == "reader-listening-preparing";
            let word = if preparing { "Not" } else { "amazement" };
            listen.state = ListenState {
                status: if preparing {
                    ListenStatus::Preparing
                } else {
                    ListenStatus::Playing
                },
                chapter: at,
                start,
                end,
                voice: Some(heart()),
                speed: 1.0,
                chapter_seconds_left: Some(14 * 60 + 20),
                word: Some(spoken_word(start, word)),
                ..ListenState::default()
            };
            listen.followed = listen.state.word.clone().map(|word| (at, word));
            if screen == "reader-listening-away" {
                listen.page_moved();
            }
            r.popovers.listen_menu = match screen {
                "reader-listening-voice" => Some(ryn_ui::reader::ListenMenu::Voice),
                "reader-listening-speed" => Some(ryn_ui::reader::ListenMenu::Speed),
                _ => None,
            };
        }
    }
}

fn spoken_word(start: u32, word: &str) -> std::ops::Range<u32> {
    let at = SPOKEN
        .find(word)
        .map_or(0, |byte| SPOKEN[..byte].chars().count() as u32);
    start + at..start + at + word.chars().count() as u32
}
