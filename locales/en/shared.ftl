## The words that many screens share. A term (a name that starts with "-") is part of
## other messages; the code never uses it alone.

# The name of the app. It is not translated.
-brand-name = Readwyn
# A list of UI text with one more item: $list is the items before ("Kazuo Ishiguro,
# Susanna Clarke"), and $item is the next item ("Ted Chiang"). Each list of names, months,
# formats, or facts joins its items with it (ryn_text::join_list). Only the separator
# between the two arguments changes: Chinese and Japanese write "{ $list }、{ $item }".
shared-list-join = { $list }, { $item }
# Two sentences of one text: $text is the sentences before ("2 changes."), and $sentence
# is the next sentence ("Your Kobo keeps the old details until you send the book
# again."). Code that puts a sentence after another sentence joins them with it
# (ryn_text::join_sentences). Only what stands between the two arguments changes: Chinese
# and Japanese write no space after "。": "{ $text }{ $sentence }".
shared-sentence-join = { $text } { $sentence }
# A text in quotation marks: the title of a book, a highlight, or a note ("“Persuasion”",
# ryn_text::quoted). Only the marks change: German writes "„{ $text }“", Japanese
# "「{ $text }」".
shared-quoted = “{ $text }”
# A percent: "22%" (ryn_text::percent). $percent is the number as the UI shows it: "22",
# "12.5". Only the sign and the space before it change: German, French, and Spanish
# write a no-break space (U+00A0) before "%".
shared-percent = { $percent }%

## The words of the messages of failure (docs/information/text.md, "Messages of failure").

# What to do after a file that the user chose did not save, and no fault of the computer
# tells why. It follows a sentence that says what did not save: "The image was not saved."
shared-choose-another-folder = Choose another folder, then try again.
# The error of a download of voices, dictionaries, fonts, or materials.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
shared-download-not-started = The download did not start. { $reason }
# The error if the user stops a download of voices, dictionaries, fonts, or materials.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
shared-download-not-stopped = The download was not stopped. { $reason }
