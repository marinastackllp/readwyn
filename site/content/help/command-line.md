+++
title = "Use Readwyn from the command line or with an AI agent · Readwyn Help"
description = "Run readwyn-cli in a terminal, or let an AI agent run it for you, to find books, read their text, and keep your shelves, status, and highlights."
weight = 110
[extra]
heading = "Use Readwyn from the command line or with an AI agent"
area = "settings"
+++

Readwyn comes with a command-line program, `readwyn-cli`. It does what the window does for your library, from a terminal. An AI agent that runs commands on your computer, for example a coding assistant, can use it to find your books, read their text, and keep your reading status, shelves, highlights, and words for you.

## Find the program

- **Mac:** the program is inside the app. To type only `readwyn-cli` in Terminal, open Settings, choose Libraries, and click **Install…** under "Command line". macOS asks for your password. If you got Readwyn from the Mac App Store, click **Copy command** there instead, then paste the command in Terminal and press Return.
- **Files on a Mac:** macOS lets `readwyn-cli` read the books in your Downloads folder. To use files in another folder, open Settings, choose Libraries, click **Add Folder…** under "Command line", and choose the folder. A file in a folder that is not in the list fails with a message that names its folder. If the list shows "Readwyn can’t read the list of the folders that readwyn-cli can use …" with **Reset…**, a newer version of Readwyn wrote the file, or it is damaged. **Reset…** keeps the old file under a new name and empties the list. Readwyn then forgets each folder, calibre library, and e-reader that you allowed: add each folder again, and select the others again when Readwyn asks.
- **Linux:** the package installs `readwyn-cli` with the app. Type `readwyn-cli` in a terminal.
- **Windows:** Readwyn adds `readwyn-cli` to Windows when it installs. Type `readwyn-cli` in Command Prompt, PowerShell, or Windows Terminal.

Run `readwyn-cli help` to see every command, and `readwyn-cli help book edit` to see the options of one command.

## Let an agent use it

Tell your agent that it can run `readwyn-cli`, and that `readwyn-cli help` lists the commands. Each command prints its answer as JSON, which an agent reads easily. For example, ask your agent to find the books you have not started, to put them on a shelf, or to sum up a chapter of a book.

If Readwyn is open, the commands go through it, and the window shows each change at once. If Readwyn is closed, the first command starts a small helper without a window that keeps your libraries open for the next commands. The helper stops by itself 2 minutes after the last command, and at once when you open Readwyn. Your agent can run many commands at the same time either way.

A long task, such as an import, goes on after its command ends if you add `--no-wait`. `readwyn-cli jobs` shows it, and `readwyn-cli job wait` waits for it. The result of a task stays for 12 hours after its end, also if the helper stops or you open Readwyn. Add `--timeout` and a number of seconds to stop waiting earlier; the task goes on. The creation of an audiobook and the download of a dictionary go on in the same way: `readwyn-cli audiobook 42` and `readwyn-cli dictionaries` show how far they are.

To save room in the answers, add `--fields` with the parts that you need to a list, for example `readwyn-cli books --fields id,title,status`, or `--jsonl` to get one line for each item.

## Complete the commands with Tab

Your shell can complete the commands, their options, and their values when you press Tab: `readwyn-cli book show moby` and Tab gives the ID of Moby-Dick. Run `completions` with the name of your shell, and add the line for your shell to its configuration:

- bash, in `~/.bashrc`: `eval "$(readwyn-cli completions bash)"`
- zsh, at the end of `~/.zshrc`: `eval "$(readwyn-cli completions zsh)"`
- fish, in `~/.config/fish/config.fish`: `readwyn-cli completions fish | source`
- PowerShell, in your profile: `readwyn-cli completions powershell | Out-String | Invoke-Expression`

## Examples

```
readwyn-cli books --search austen
readwyn-cli book show 42
readwyn-cli book status 42 currently-reading
readwyn-cli shelf add "Summer reading" 42 57
readwyn-cli book toc 42
readwyn-cli book text 42 --chapter 3
readwyn-cli highlight add 42 --text "It is a truth universally acknowledged" --note "First line"
readwyn-cli book open 42
```

A book has a number, its ID: `books` gives it. If you have more than one library, add `--library` and the name of the library to a command, for example `readwyn-cli books --library Work`. Without it, a command works on your first library.

Reading the text of a book with `book text` or `book search` does not count as reading: it adds no reading time and does not move your place in the book.

A command that removes something, such as `book remove`, does nothing until you add `--yes`.

When a command fails, it prints the reason as JSON and ends with a number that tells the kind of the problem: 2 for a mistake in the command, 3 if a book or another thing is not found, 4 for a problem with the network or a connection, 5 if the access is not allowed, 6 if a wait reached its `--timeout`, and 1 for any other problem.

## The commands

**Your libraries and books**

- `status`: what Readwyn is connected to, which process keeps your libraries open, and your libraries. `version`: the version of Readwyn. `host stop`: stop the helper that keeps your libraries open while Readwyn is closed.
- `libraries`, `library create`, `library rename`, `library delete`, `library order`: list, change, and order your libraries. `library check` checks the book files for Library health, and `library compact` makes the library take less space.
- `books`: the books of a library, with filters such as `--search`, `--status`, `--shelf`, `--smart-shelf`, `--author`, `--series`, and `--tag`, and `--sort`.
- `book show`: everything about one book. `book add` adds book files, and `book remove` removes books.
- `book edit`: change the title, the authors, the series, the tags, and the other details.
- `book status`, `book rate`, `book review`, `book progress`: your reading status, your rating in stars, your review, and how far you have read. `book review --spoilers` marks a review that tells the story. `book progress 42 --chapter 3` puts your place at the start of chapter 3, and `book show` then tells the reading time left.
- `book file` and `book cover`: where the book file and the cover are on your computer. `book cover 42 --taller` gets a taller cover from the internet if there is one.
- `book fetch-details` and `book count-words`: fetch the details from the internet, and count the words. `book lookup` shows what the internet has about a book, without a change.
- `details fetch`, `details found`, `details apply`: fetch the missing details of many books, look at what was found, and keep it. `covers find`, `covers found`, `covers apply` do the same for better covers. What was found stays for 12 hours.
- `book open`: open the book in the reader of Readwyn.
- `book split`: the parts of a book, and with `--part` and `--apply`, new books from them. `library convert` converts the books in older formats to EPUB.
- `shelves`, `shelf add`, `shelf remove`, `shelf rename`, `shelf delete`: your shelves.
- `smart-shelf show`, `smart-shelf preview`, `smart-shelf save`, `smart-shelf delete`: your smart shelves. `smart-shelf show` prints the rules as JSON. Change them, and give them back with `smart-shelf save NAME --rules FILE`, or with `--rules -` to read them from the input.
- `facets`: the authors, series, tags, languages, and genres of a library, with their numbers of books. `series`: the books of one series in order.

**The text of a book, your highlights, and your words**

- `book toc`: the chapters of a book. `book text`: the text of a chapter, or of the whole book with `--all`. `book search`: find text in a book.
- `highlights`: your highlights and notes. `highlights export`: the highlights of a book as Markdown or plain text, as "Export" saves them.
- `highlight add`, `highlight edit`, `highlight delete`: make, change, and delete a highlight. `highlight delete` prints the whole highlight: give that output to `highlight restore` to get the highlight back.
- `bookmarks`, `bookmark add`, `bookmark remove`: your bookmarks.
- `comic pages` lists the pages of a comic, and `comic page 42 3 --out page.jpg` saves page 3 as an image, which an agent that sees images can read.
- `words`, `word save`, `word remove`: My Words. `define`: look a word up in your downloaded dictionaries.
- `dictionaries`, `dictionary download`, `dictionary stop`, `dictionary remove`, `dictionary order`: your dictionaries. `dictionary stop` also stops a download that you started in Readwyn or with another command.
- `audiobook`, `audiobook create`, `audiobook stop`, `audiobook remove`: the audiobook of a book on your computer. `audiobook stop` also stops an audiobook that you started in Readwyn or with another command.

**Your reading, imports, and devices**

- `stats` and `year-review`: your reading in numbers.
- `calibre scan` and `import calibre`: import a calibre library. `calibre scan` also tells, for each book, whether your library has it already. `jobs`, `job wait`, `job stop`: follow an import.
- `devices`, `device books`, `device import`, `device send`, `device sync`, `device eject`: your Kobo or Kindle. `device import` lists the books that your library does not have, and brings in the ones that you name, or all of them with `--all`. `device sync` gives each change an ID: add `--apply` with `--only` or `--skip` and the IDs to apply some of them. The sync with an e-reader is experimental in the beta.
- `device remove` deletes books from the e-reader, `device rename` gives it a name, `device options` shows and changes its options, `device forget` forgets an e-reader that you no longer use, `device backups` lists the backups of your e-readers, and `device restore` puts a backup back on the e-reader. `device restore` does not reach an e-reader that connects over MTP (a newer Kindle, or a Tolino with Android): use Settings › E-readers in the app for this device.
- `services` and `service sync`: Goodreads. `service connect` prints the address where you allow Readwyn, and waits until you did. `service key` saves a developer key that it reads from the input, `service disconnect` disconnects the account, and `service history` lists the recent syncs.
- `health`: what Library health found. `health findings` lists the books of one check, `health fix` shows a fix and makes it with `--apply`, and `health ignore` hides a finding.
- `duplicates`: the books that look like duplicates. `duplicates merge` and `book merge` merge them with `--apply`, `duplicates ignore` tells Readwyn that books are not duplicates, and `duplicates unignore` takes that back.
- `server status` and `server code`: Readwyn server, and a pairing code for another computer.
- `computers` lists the computers that connect to yours. `computer allow`, `computer deny`, `computer level`, and `computer remove` answer their requests and change their access. To allow a new computer, add `--number` with the 6-digit number that both computers show. To allow a paired computer that asks for another level, add `--level` with that level.
- `guests` shows what a computer with the level Guest sees of your reading. `--status`, `--progress`, and `--rating`, each with `on` or `off`, change it.
- `connect` shows the libraries of another computer (add `--yes`), and `connect --this-computer` shows yours again. Both computers must be paired first: `pair ADDRESS CODE` pairs with the code that the other computer shows and connects to it, for example `readwyn-cli pair 192.168.1.20:7313 123456`. `pair ADDRESS ask` asks the other computer to allow yours instead: run it again after you allowed it there. `server forget ADDRESS SERVER` connects to a server and, if its key changed, forgets it, so that you can pair again. Readwyn shows the change in the window when it starts again.
- `offline`, `offline add`, `offline remove`, `offline clear`: the books that your computer keeps while it shows the libraries of another computer.
