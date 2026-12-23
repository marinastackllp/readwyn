//! Small labels that the app and the Quick Look extension share.

/// `n` with its digits in groups, as the language of the app writes them: "4,912" in
/// English, "4.912" in German (`ryn_text::group_digits_in`).
pub use ryn_text::group_digits;

/// The name of a language code in the language of the app, or the code if the app has no
/// name for it.
pub fn language_name(code: &str) -> &str {
    match code {
        "eng" | "en" => ryn_text::text!("labels-english"),
        "tam" | "ta" => ryn_text::text!("labels-tamil"),
        "fra" | "fre" | "fr" => ryn_text::text!("labels-french"),
        "deu" | "ger" | "de" => ryn_text::text!("labels-german"),
        "spa" | "es" => ryn_text::text!("labels-spanish"),
        "ita" | "it" => ryn_text::text!("labels-italian"),
        "por" | "pt" => ryn_text::text!("labels-portuguese"),
        "nld" | "dut" | "nl" => ryn_text::text!("labels-dutch"),
        "rus" | "ru" => ryn_text::text!("labels-russian"),
        "jpn" | "ja" => ryn_text::text!("labels-japanese"),
        "zho" | "chi" | "zh" => ryn_text::text!("labels-chinese"),
        "hin" | "hi" => ryn_text::text!("labels-hindi"),
        "mal" | "ml" => ryn_text::text!("labels-malayalam"),
        "tel" | "te" => ryn_text::text!("labels-telugu"),
        "kan" | "kn" => ryn_text::text!("labels-kannada"),
        "ben" | "bn" => ryn_text::text!("labels-bengali"),
        "ara" | "ar" => ryn_text::text!("labels-arabic"),
        "kor" | "ko" => ryn_text::text!("labels-korean"),
        "swe" | "sv" => ryn_text::text!("labels-swedish"),
        "pol" | "pl" => ryn_text::text!("labels-polish"),
        "ces" | "cze" | "cs" => ryn_text::text!("labels-czech"),
        "fin" | "fi" => ryn_text::text!("labels-finnish"),
        "lat" | "la" => ryn_text::text!("labels-latin"),
        "ell" | "gre" | "el" => ryn_text::text!("labels-greek"),
        "grc" => ryn_text::text!("labels-ancient-greek"),
        other => other,
    }
}
