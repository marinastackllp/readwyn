# The text of the UI and its translations

Read this file if you add or change a text that the app shows or speaks, a message of failure, or a translation.

Each text that the app shows or speaks is a Fluent message. The English messages are in `locales/en/*.ftl`, and each translation is in `locales/<language>/`. Its folder `source/` records the English text that the translation was made from.

Start in `crates/ryn-text/src/lib.rs`: the macro `text!`, the argument `$system`, and the fallback to English. `crates/ryn-text/src/languages.rs` chooses the language of the app. `crates/ryn-text/src/line_break.rs` has the line breaks that Readwyn makes itself.

The tests are in `crates/ryn-text/tests/`. `ui_text.rs` scans the code for text outside `locales/`. `translations.rs` checks each translation, and its head gives the command that lists the missing and stale messages. `system_words.rs` checks the words of each system.

`crates/ryn-api/src/fault.rs` has the messages of the faults. The Language settings and the fonts of the scripts are in `languages/` of `crates/ryn-view/src/` and `crates/ryn-ui/src/`.

`rg` skips the translations. Use `rg --no-ignore-dot PATTERN locales`.

For the place of a failure on the screen, read `docs/information/interface.md`, "Show a failure". For a text that only a screen reader speaks, read `docs/information/accessibility.md`, "Descriptions and spoken words".

## Decisions of the owner

- The owner decided that agents write and review the 12 translations in `locales/`, and that no person reads a translation before its release. Do not wait for a human reviewer.
- The owner decided that readwyn.com and the store listings (such as `macos/store/en-US/`) are in English only. Do not translate them when the app gets a language.
- The page of the books that Readwyn makes has the name "Readwyn Classics". Never use "free" in its name or in a headline: only the message `book-sources-free` says that the books are free.

## Code that uses a text

- Code that sorts, selects, or branches uses the value behind a UI text, not its words, because a translation changes them: a flag, a count of days, an enum variant (`KoboError::AfterCommit`). An error of another process can be in another language: read its `kind` or `ApiError::mark`, never its message. A comparison with `Fault::message()` is safe only for an error that the same process made.
- If code compares or stores a value that the UI also names, keep the value as a fixed English key, never as the translated words. Give its words with `text!` in a separate function where the value is shown, as `field_words` in `crates/ryn-view/src/book/actions.rs` does.
- One sentence of the UI is one message, with arguments and a plural selector on `$count`, because each translation needs its own word order and plural forms. Rust code never builds a sentence from fragments or by a condition, never picks a singular or a plural word, and never makes a plural itself, for example with an added "s". Each form of a sentence gets its own message, as the four `reader-lookup-offer*` messages do.
- If code picks a word inside a sentence (week, month, year), it passes a fixed key as an argument, not a translated word. The message selects its own words by that key, as `stats-none-this` in `locales/en/stats.ftl` does with `$range`.
- Write a line of two parts, or a line with a bold part, as one message, with the bold part as an argument. Draw it as one `gpui::StyledText` with a highlight on the range, not as elements with a gap. A gap puts a space where Japanese and Chinese write none, and the second element wraps in its own narrow column. Examples: `ryn_view::sync::direction_count`, and `server_line` of `crates/ryn-ui/src/window/sidebar.rs`.
- Join the items of a list with `ryn_text::join_list`, and sentences with `ryn_text::join_sentences`. Write a quote with `ryn_text::quoted` and a percent with `ryn_text::percent`. The separators and the marks differ in each language.
- Never slice a text of `text!` to get a shorter form: the letters and the length differ in each language. Give the short form its own message id, as `stats-month-short-1` does.
- A debug selector and an element id stay in English in every language, so that the tests find them. If a control used its label as its id, give it a separate English literal with the comment `// Not UI text:`, and take only the label from `text!`.
- The scan of `crates/ryn-text/tests/checks/ui_text.rs` misses some UI text: a single lowercase word, and a word that touches an escape such as `\u{a0}` (`", now\u{a0}{now}"`). A pass of the scan does not prove that a screen has no text in its code: read its short literals too.
- An `ApiError` or a step name from another device shows in the language of the server of that device, because the protocol sends words and not message ids. This is a known limit, not a fault to repair.

## A new or changed English message

- Put a new message in the file of `locales/en/` that has the name of its feature module in `ryn-view` and `ryn-ui`. A shared widget uses `ui.ftl`. Without a feature, use the module name (`login-item.ftl`). A backend crate uses its name without `ryn-` (`kobo.ftl`), and the crates split from `ryn-core` use `core.ftl`. Tests check only that the id starts with the file name.
- Name a message id after the role of the text, not after its wording. If you only reword the English, keep the id. If the English gets another meaning, use a new id: the translations then lack the message and fall back to English, and do not show the old meaning.
- Give each place in the UI its own message, also if another place has the same words now. Share one message only if the words of the two places must always be equal.
- If the id does not make clear where the UI shows the message, write a `#` comment above the message that names the place. No test checks this: the tests require only the `##` comment at the top of the file.
- A message in `locales/en/` and its board in `design/quire/` have the same words: if you change one, change the other. A test that compares a board with the UI takes the words from `text!`, not from a copy in the test.
- Do not write "Kobo" as the general word for an e-reader: a fixed label says "device", because Readwyn supports more than one maker. If a text is about the connected device, take the maker from its model with `maker_of` or `named_maker` (`crates/ryn-view/src/sync/mod.rs`).
- Fluent trims the spaces at both ends of a message. If a message in `locales/` must start or end with a space, write the space as a placeable: `{ " " }`, or `{ "\u00A0" }` for a no-break space.

## Messages of failure

- Write a message of failure in two parts. First name the thing that the user knows (a book, an e-reader, a download) and what failed for it. Then give one of these: a step for the user, what Readwyn does next without the user, or what is kept if the user needs to do nothing. A test checks this only for the messages of `Fault`.
- If a button beside the message does the next step ("Try again", "Give access…", "Reset…"), the message does not have to say that step.
- If a failure stays on the screen (a notice, the state of a row, a stopped download) and the user can fix it, put a button for the fix beside the message. Its label starts with a verb: "Try again", "Give access…".
- An error toast has no button to retry, only "Dismiss" (`crates/ryn-ui/src/window/toast.rs`). The toast of a refused note also has "Copy". If the user can repeat the step, end the message of the toast with "then try again": the user repeats the step from its own control, which is still on the screen.
- A message of failure shows no error number, HTTP status, or error type. It names no internal part (job, index, cache, socket, call, process, thread, lock) and no program that the user did not start, such as `launchctl`. The tests stop only the text of an error, `process`, and `socket`.
- A message of failure shows no path inside the app folder, the cache, or a library data folder: it says what the file holds, as `core-file-unreadable` does. Show a file or folder that the user chose by its name only. If a step lists files of an e-reader one by one, show each path on the e-reader, as `mtp-changed` does.
- If the app refuses an input (a name, a code, a number), the message says which input is valid, for example the limit or the range, as `server-port-range` in `locales/en/server.ftl` does. It does not only say that the input is wrong.
- `Fault::message` (`crates/ryn-api/src/fault.rs`) is complete by itself. If a fault stops a step of the user, begin with a sentence that says what was not done, then add the fault message unchanged as `$reason`, as `reader-highlight-not-saved` does. `not_done` in `crates/ryn-view/src/failure.rs` puts the two together, and `call` of a window takes that sentence. If an error already says what was not done, mark it with `ErrorMark::SaysWhatFailed`: it then shows alone.
- If a message takes `$reason`, its comment names the messages that can fill it, and says if they are whole sentences or clauses. The full stop after `$reason` depends on this, and no test checks it.
- If one item of an import, a sync, or a send fails, its reason is a short clause about that item, and the row of the item continues to show it. The message of the full step tells the user what happened to the other items.

## Write a translation

- Before you translate a message, read its English text, its comment in `locales/en/`, and the board of the screen that shows it. The English text alone does not give the meaning or the space.
- If an English message can mean two things, and neither its comment nor its board decides, make the comment in `locales/en/` clearer. Do not change the English words or the message id.
- Do not shorten a text, merge it with another text, or alter its letter case, unless the English message does the same. If a text does not fit its place, change the layout of the screen, not the translation. No test finds a shortened translation.
- If a wrong text comes from how the code builds it, for example in English word order, correct the code. Do not work around it in `locales/<language>/`.
- Keep the English form of each product name (Kobo, Kindle, Tolino), device model, font name, and file format. No test finds one that a translator changed. The name Readwyn comes from the term `-brand-name`, which is also never translated.
- French and Portuguese also choose the plural variant `[one]` for the number 0. If such a message shows its count, write the variable in `[one]`, never the digit 1 or a word for one: else the app says "1" for zero items. If the English has a variant for an exact number (`[0]`) and its words differ in the language, keep that variant. The tests of `crates/ryn-text/tests/checks/translations.rs` find neither fault.
- In `locales/pl/`, put a no-break space (U+00A0) between a number and the word that it counts, for a variable such as `$count` and for a literal number. A year is different: join it to the word before it, as in `stats-year-title`. No test checks this rule. The other languages do not need it for a count.
- In the German, Dutch, Polish, and Brazilian Portuguese messages that GPUI draws, put a word joiner (U+2060) after the hyphen of "e-reader" and "e-book". Without it, GPUI can end a line with a lone "e-". No test checks this: `a_hyphen_that_starts_a_word_keeps_the_word` finds only a hyphen after a space.
- If a message gives the name of a file that the app saves (`stats-image-name`), use only plain spaces in it: no no-break space and no word joiner, because the text becomes the real file name on the disk.
- `crates/ryn-math/src/speech.rs` joins the messages of `math.ftl` in English word order, with the English pauses, for every language. A translation can change only the text of each message. Choose words that a listener understands in that fixed order.

## Review a translation

- An agent that did not write a translation must review it against the English. The reviewer looks for the faults that `crates/ryn-text/tests/checks/translations.rs` does not find: a changed meaning, unnatural words, a wrong register, or a text too long for its board. If the translator rejects a finding, a third agent decides. After the corrections, a new reviewer reads the changed messages and their neighbours. Repeat until a review has no finding.
- A new language is complete only after two reviews of all its files together find nothing. One review compares the terms, the register, and the form of labels between files. In the other, an agent that has not seen the English translates the texts back into English, and the result is compared with `locales/en/`. The due list of `crates/ryn-text/tests/checks/translations.rs` must also name no missing message.

## Check the screens of a language

- To check every screen in a language, run `THEMES=light tools/readwyn-linux box capture --language L OUT` for each language and for English. Also capture the dark theme in `ta` and `ja`, and one CJK language after `tools/readwyn-linux box fonts hide SCRIPT`, with `RYN_SCRIPT_FONTS` set to the Readwyn fonts. If the owner asks for the check on Windows (`tools/readwyn-windows capture --language L`), only `ta`, `ja`, `zh-Hans`, `zh-Hant`, `ko`, `pl`, and `de` are necessary: the first five use other system fonts on Windows, the last two have long texts.
- The captures of the screens in each language come from Linux and Windows only. Nothing checks the translated menu bar of macOS, so look at it by hand if you change its texts.
- Give a reviewer agent about 40 captured screens of a language, each with its English capture and its board in `design/quire/`. For a Windows capture, add the Linux capture of the same language and commit. After the fixes, capture again and run `tools/capture-diff compare OLD NEW`: a new reviewer reads only the changed screens and those that had a fault. Stop when a review finds nothing.
- Do not report these in a review of captures: a narrow label that breaks inside "裝置" or "デバイス", a device name that breaks at a space, a Spanish or Dutch count that separates from its noun, or, on Windows, other glyph shapes and the caption buttons. The comic zoom scroll and the reader page numbers vary between two captures of the same build.
- Bold Traditional Chinese looks light on Windows. Microsoft JhengHei UI has only the weights 290, 400, and 700, and DirectWrite uses the light-looking 700 face for weight 600. Windows itself looks the same. This is accepted: keep this font first in its list of `WINDOWS` in `crates/ryn-ui/src/languages/system_fonts.rs`, and do not add simulated bold for it.
- To check a script that has only its Readwyn font, use `tools/readwyn-linux box`: run `fonts hide japanese`, then `capture --language ja OUT` with `RYN_SCRIPT_FONTS` set to the font folder, then `fonts show japanese`. Open some captures yourself and look for empty boxes in the place of letters.
- To fill the folder of `RYN_SCRIPT_FONTS`, run `ryn-make-fonts scripts publish SOURCE_DIR OUT`. It names each face by its SHA-256 in `OUT/fonts/`. Copy each face to `<script id>/<name>`, with the `name` of the row in `crates/ryn-assets/src/script_fonts_table.rs` that has this `sha256`. Never commit these fonts.
