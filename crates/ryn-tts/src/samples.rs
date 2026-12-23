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

pub fn clip(id: &str) -> Option<&'static [u8]> {
    crate::clips::CLIPS
        .iter()
        .find(|(v, _)| *v == id)
        .map(|(_, bytes)| *bytes)
}
