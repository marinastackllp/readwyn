//! The samples of the voices: what the play button of Settings plays.
//!
//! A ready voice speaks the sample text of its language ([`text`]). A voice that is not
//! on this computer plays the clip that ships with the app ([`clip`]): an Ogg Opus file of
//! a few seconds, with the AI mark, that `cargo run -p ryn-tts --example make-samples`
//! makes from the voices. A clip is not a voice and not a model: a fresh install still has
//! no voice on disk.

/// The sample text of a language (a BCP 47 primary tag). Readwyn's own text.
pub fn text(language: &str) -> &'static str {
    match language {
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        "fr" => "Bonjour. Je peux vous lire vos livres à voix haute, page après page.",
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        "es" => "Hola. Puedo leer tus libros en voz alta, página tras página.",
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        "pt" => "Olá. Posso ler os seus livros em voz alta, página após página.",
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        "sv" => "Hej. Jag kan läsa dina böcker högt, sida efter sida.",
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        "de" => "Hallo. Ich kann dir deine Bücher vorlesen, Seite für Seite.",
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        "it" => "Ciao. Posso leggere ad alta voce i tuoi libri, pagina dopo pagina.",
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        "nl" => "Hallo. Ik kan je boeken voorlezen, bladzijde na bladzijde.",
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        "pl" => "Cześć. Mogę czytać twoje książki na głos, strona po stronie.",
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        "cs" => "Ahoj. Můžu vám číst vaše knihy nahlas, stránku po stránce.",
        "zh" => "你好。我可以一页一页地为你朗读你的书。",
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        "fi" => "Hei. Voin lukea kirjasi ääneen, sivu sivulta.",
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        "ru" => "Привет. Я могу читать ваши книги вслух, страницу за страницей.",
        // Not UI text: a sample sentence in the language of the voice, which the voice speaks: data of that language.
        _ => "Hello. I can read your books aloud, one page after another.",
    }
}

/// The clip of the voice `id` that ships with the app, if there is one.
pub fn clip(id: &str) -> Option<&'static [u8]> {
    crate::clips::CLIPS
        .iter()
        .find(|(v, _)| *v == id)
        .map(|(_, bytes)| *bytes)
}
