# Word counts of public-domain books

This table records the word counts that the blog posts give for public-domain books. A post gives a word count of a book only if this table has it. Ask the owner before you download a book to count its words (`docs/information/website.md`, "Privacy and decisions of the owner").

## Method

The method is that of the post `how-many-words-in-a-novel` ("Word counts of well-known novels"), so that the counts of all posts agree.

- **Source.** The plain-text file of the book from Project Gutenberg: `https://www.gutenberg.org/cache/epub/<number>/pg<number>.txt`. Wait 2 seconds between two downloads. The files go to `target/blog-books/`, which git ignores. Do not commit a book file.
- **The text that counts.** The lines after Gutenberg's start line (`*** START OF THE PROJECT GUTENBERG EBOOK ... ***`) and before its end line (`*** END OF THE PROJECT GUTENBERG EBOOK ... ***`). The title, the contents list, the chapter headings, and each note or preface of the file are in the count.
- **A word.** Split the text at white space, at em dashes (U+2014), at en dashes (U+2013), and at double hyphens (`--`). Each piece that is not empty is one word.
- **The number.** Round the count to the nearest hundred. A sum of several files is the sum of their exact counts, rounded.
- **The tool.** Count with a one-off command. The repository has no tool for it.
- **A count that exists.** If this table has a book, a post uses that count. Do not count the book again.
- **A new count.** Add a row: the book, the translator if any, the Gutenberg ebook number, the date of the download, and the count.

A file can change after a correction of Project Gutenberg. A count made later can then differ by a few words. The files of 2026-11-10 gave the same 15 counts as the files of 2026-11-02.

## Counts

### The counts of `how-many-words-in-a-novel`

| Book | Translator | Gutenberg ebook | Downloaded | Words |
|---|---|---|---|---|
| Strange Case of Dr Jekyll and Mr Hyde, by Robert Louis Stevenson |  | [43](https://www.gutenberg.org/ebooks/43) | 2026-11-02 | 25,700 |
| Alice's Adventures in Wonderland, by Lewis Carroll |  | [11](https://www.gutenberg.org/ebooks/11) | 2026-11-02 | 26,800 |
| A Christmas Carol, by Charles Dickens |  | [46](https://www.gutenberg.org/ebooks/46) | 2026-11-02 | 28,600 |
| The Time Machine, by H. G. Wells |  | [35](https://www.gutenberg.org/ebooks/35) | 2026-11-02 | 32,600 |
| Heart of Darkness, by Joseph Conrad |  | [219](https://www.gutenberg.org/ebooks/219) | 2026-11-02 | 38,500 |
| The Great Gatsby, by F. Scott Fitzgerald |  | [64317](https://www.gutenberg.org/ebooks/64317) | 2026-11-02 | 48,600 |
| Treasure Island, by Robert Louis Stevenson |  | [120](https://www.gutenberg.org/ebooks/120) | 2026-11-02 | 69,100 |
| Frankenstein, by Mary Shelley |  | [84](https://www.gutenberg.org/ebooks/84) | 2026-11-02 | 75,200 |
| Wuthering Heights, by Emily Brontë |  | [768](https://www.gutenberg.org/ebooks/768) | 2026-11-02 | 116,600 |
| Pride and Prejudice, by Jane Austen |  | [42671](https://www.gutenberg.org/ebooks/42671) | 2026-11-02 | 122,500 |
| Jane Eyre, by Charlotte Brontë |  | [1260](https://www.gutenberg.org/ebooks/1260) | 2026-11-02 | 187,200 |
| Moby-Dick, by Herman Melville |  | [2701](https://www.gutenberg.org/ebooks/2701) | 2026-11-02 | 214,400 |
| Middlemarch, by George Eliot |  | [145](https://www.gutenberg.org/ebooks/145) | 2026-11-02 | 318,600 |
| War and Peace, by Leo Tolstoy | Louise and Aylmer Maude | [2600](https://www.gutenberg.org/ebooks/2600) | 2026-11-02 | 565,400 |
| Les Misérables, by Victor Hugo | Isabel Florence Hapgood | [135](https://www.gutenberg.org/ebooks/135) | 2026-11-02 | 567,500 |

### Sherlock Holmes, by Arthur Conan Doyle

| Book | Translator | Gutenberg ebook | Downloaded | Words |
|---|---|---|---|---|
| A Study in Scarlet |  | [244](https://www.gutenberg.org/ebooks/244) | 2026-11-10 | 43,500 |
| The Sign of the Four |  | [2097](https://www.gutenberg.org/ebooks/2097) | 2026-11-10 | 43,200 |
| The Adventures of Sherlock Holmes |  | [1661](https://www.gutenberg.org/ebooks/1661) | 2026-11-10 | 104,700 |
| The Memoirs of Sherlock Holmes |  | [834](https://www.gutenberg.org/ebooks/834) | 2026-11-10 | 95,700 |
| The Hound of the Baskervilles |  | [2852](https://www.gutenberg.org/ebooks/2852) | 2026-11-10 | 59,400 |
| The Return of Sherlock Holmes |  | [108](https://www.gutenberg.org/ebooks/108) | 2026-11-10 | 112,500 |
| The Valley of Fear |  | [3289](https://www.gutenberg.org/ebooks/3289) | 2026-11-10 | 58,100 |
| His Last Bow |  | [2350](https://www.gutenberg.org/ebooks/2350) | 2026-11-10 | 59,200 |
| The Case-Book of Sherlock Holmes |  | [69700](https://www.gutenberg.org/ebooks/69700) | 2026-11-10 | 83,200 |
| The nine books together | | 244, 2097, 1661, 834, 2852, 108, 3289, 2350, 69700 | 2026-11-10 | 659,600 |

### The Oz books of L. Frank Baum

| Book | Translator | Gutenberg ebook | Downloaded | Words |
|---|---|---|---|---|
| The Wonderful Wizard of Oz |  | [55](https://www.gutenberg.org/ebooks/55) | 2026-11-10 | 39,700 |
| The Marvelous Land of Oz |  | [54](https://www.gutenberg.org/ebooks/54) | 2026-11-10 | 42,000 |
| Ozma of Oz |  | [486](https://www.gutenberg.org/ebooks/486) | 2026-11-10 | 38,800 |
| Dorothy and the Wizard in Oz |  | [420](https://www.gutenberg.org/ebooks/420) | 2026-11-10 | 42,100 |
| The Road to Oz |  | [485](https://www.gutenberg.org/ebooks/485) | 2026-11-10 | 39,400 |
| The Emerald City of Oz |  | [517](https://www.gutenberg.org/ebooks/517) | 2026-11-10 | 53,900 |
| The Patchwork Girl of Oz |  | [955](https://www.gutenberg.org/ebooks/955) | 2026-11-10 | 57,600 |
| Tik-Tok of Oz |  | [956](https://www.gutenberg.org/ebooks/956) | 2026-11-10 | 48,400 |
| The Scarecrow of Oz |  | [957](https://www.gutenberg.org/ebooks/957) | 2026-11-10 | 45,900 |
| Rinkitink in Oz |  | [958](https://www.gutenberg.org/ebooks/958) | 2026-11-10 | 49,300 |
| The Lost Princess of Oz |  | [959](https://www.gutenberg.org/ebooks/959) | 2026-11-10 | 47,300 |
| The Tin Woodman of Oz |  | [960](https://www.gutenberg.org/ebooks/960) | 2026-11-10 | 44,500 |
| The Magic of Oz |  | [419](https://www.gutenberg.org/ebooks/419) | 2026-11-10 | 39,500 |
| Glinda of Oz |  | [961](https://www.gutenberg.org/ebooks/961) | 2026-11-10 | 39,700 |
| The fourteen books together | | 55, 54, 486, 420, 485, 517, 955, 956, 957, 958, 959, 960, 419, 961 | 2026-11-10 | 628,100 |

### The Anne books of L. M. Montgomery

| Book | Translator | Gutenberg ebook | Downloaded | Words |
|---|---|---|---|---|
| Anne of Green Gables |  | [45](https://www.gutenberg.org/ebooks/45) | 2026-11-10 | 103,200 |
| Anne of Avonlea |  | [47](https://www.gutenberg.org/ebooks/47) | 2026-11-10 | 91,100 |
| Anne of the Island |  | [51](https://www.gutenberg.org/ebooks/51) | 2026-11-10 | 77,300 |
| Anne's House of Dreams |  | [544](https://www.gutenberg.org/ebooks/544) | 2026-11-10 | 80,400 |
| Rainbow Valley |  | [5343](https://www.gutenberg.org/ebooks/5343) | 2026-11-10 | 81,700 |
| Rilla of Ingleside |  | [3796](https://www.gutenberg.org/ebooks/3796) | 2026-11-10 | 105,100 |
| Chronicles of Avonlea |  | [1354](https://www.gutenberg.org/ebooks/1354) | 2026-11-10 | 66,600 |
| Further Chronicles of Avonlea |  | [5340](https://www.gutenberg.org/ebooks/5340) | 2026-11-10 | 71,000 |
| The six novels together (without the two Chronicles) | | 45, 47, 51, 544, 5343, 3796 | 2026-11-10 | 538,800 |

This file has no count of Anne of Windy Poplars (1936) or Anne of Ingleside (1939). No file of them was downloaded.

### The d'Artagnan books of Alexandre Dumas

| Book | Translator | Gutenberg ebook | Downloaded | Words |
|---|---|---|---|---|
| The Three Musketeers | not named in the file | [1257](https://www.gutenberg.org/ebooks/1257) | 2026-11-10 | 230,300 |
| Twenty Years After | not named in the file | [1259](https://www.gutenberg.org/ebooks/1259) | 2026-11-10 | 243,000 |
| The Vicomte de Bragelonne (part 1 of 4 of the novel in Gutenberg's edition) | not named in the file | [2609](https://www.gutenberg.org/ebooks/2609) | 2026-11-10 | 190,500 |
| Ten Years Later (part 2 of 4) | not named in the file | [2681](https://www.gutenberg.org/ebooks/2681) | 2026-11-10 | 187,900 |
| Louise de la Vallière (part 3 of 4) | not named in the file | [2710](https://www.gutenberg.org/ebooks/2710) | 2026-11-10 | 168,600 |
| The Man in the Iron Mask (part 4 of 4) | not named in the file | [2759](https://www.gutenberg.org/ebooks/2759) | 2026-11-10 | 174,600 |
| The Vicomte de Bragelonne, the four parts together | | 2609, 2681, 2710, 2759 | 2026-11-10 | 721,500 |
| The six files together | | 1257, 1259, 2609, 2681, 2710, 2759 | 2026-11-10 | 1,194,800 |

Each of the four files of The Vicomte de Bragelonne starts with a note of the Gutenberg edition on how the novel is split. The count of a file includes its note.

### Long novels

| Book | Translator | Gutenberg ebook | Downloaded | Words |
|---|---|---|---|---|
| Clarissa, by Samuel Richardson, volume 1 of 9 |  | [9296](https://www.gutenberg.org/ebooks/9296) | 2026-11-10 | 108,200 |
| Clarissa, volume 2 |  | [9798](https://www.gutenberg.org/ebooks/9798) | 2026-11-10 | 108,600 |
| Clarissa, volume 3 |  | [9881](https://www.gutenberg.org/ebooks/9881) | 2026-11-10 | 107,700 |
| Clarissa, volume 4 |  | [10462](https://www.gutenberg.org/ebooks/10462) | 2026-11-10 | 109,700 |
| Clarissa, volume 5 |  | [10799](https://www.gutenberg.org/ebooks/10799) | 2026-11-10 | 106,800 |
| Clarissa, volume 6 |  | [11364](https://www.gutenberg.org/ebooks/11364) | 2026-11-10 | 106,100 |
| Clarissa, volume 7 |  | [11889](https://www.gutenberg.org/ebooks/11889) | 2026-11-10 | 110,400 |
| Clarissa, volume 8 |  | [12180](https://www.gutenberg.org/ebooks/12180) | 2026-11-10 | 107,300 |
| Clarissa, volume 9 |  | [12398](https://www.gutenberg.org/ebooks/12398) | 2026-11-10 | 102,400 |
| Clarissa, the nine volumes together | | 9296, 9798, 9881, 10462, 10799, 11364, 11889, 12180, 12398 | 2026-11-10 | 967,300 |
| The Count of Monte Cristo, by Alexandre Dumas | not named in the file | [1184](https://www.gutenberg.org/ebooks/1184) | 2026-11-10 | 463,400 |
| Don Quixote, by Miguel de Cervantes | John Ormsby | [996](https://www.gutenberg.org/ebooks/996) | 2026-11-10 | 427,600 |
| David Copperfield, by Charles Dickens |  | [766](https://www.gutenberg.org/ebooks/766) | 2026-11-10 | 357,200 |
| Dombey and Son, by Charles Dickens |  | [821](https://www.gutenberg.org/ebooks/821) | 2026-11-10 | 357,300 |
| Bleak House, by Charles Dickens |  | [1023](https://www.gutenberg.org/ebooks/1023) | 2026-11-10 | 355,600 |
| The Way We Live Now, by Anthony Trollope |  | [5231](https://www.gutenberg.org/ebooks/5231) | 2026-11-10 | 354,200 |
| The Brothers Karamazov, by Fyodor Dostoyevsky | Constance Garnett | [28054](https://www.gutenberg.org/ebooks/28054) | 2026-11-10 | 351,900 |
| The History of Tom Jones, a Foundling, by Henry Fielding |  | [6593](https://www.gutenberg.org/ebooks/6593) | 2026-11-10 | 351,800 |
| Anna Karenina, by Leo Tolstoy | Constance Garnett | [1399](https://www.gutenberg.org/ebooks/1399) | 2026-11-10 | 350,700 |
| He Knew He Was Right, by Anthony Trollope |  | [5140](https://www.gutenberg.org/ebooks/5140) | 2026-11-10 | 343,700 |
| Little Dorrit, by Charles Dickens |  | [963](https://www.gutenberg.org/ebooks/963) | 2026-11-10 | 339,700 |
| Martin Chuzzlewit, by Charles Dickens |  | [968](https://www.gutenberg.org/ebooks/968) | 2026-11-10 | 338,200 |
| Our Mutual Friend, by Charles Dickens |  | [883](https://www.gutenberg.org/ebooks/883) | 2026-11-10 | 326,900 |
| Nicholas Nickleby, by Charles Dickens |  | [967](https://www.gutenberg.org/ebooks/967) | 2026-11-10 | 324,600 |
| Daniel Deronda, by George Eliot |  | [7469](https://www.gutenberg.org/ebooks/7469) | 2026-11-10 | 311,400 |
| Vanity Fair, by William Makepeace Thackeray |  | [599](https://www.gutenberg.org/ebooks/599) | 2026-11-10 | 304,500 |
| The Pickwick Papers, by Charles Dickens |  | [580](https://www.gutenberg.org/ebooks/580) | 2026-11-10 | 302,400 |
| The Mysteries of Udolpho, by Ann Radcliffe |  | [3268](https://www.gutenberg.org/ebooks/3268) | 2026-11-10 | 291,600 |
| Ulysses, by James Joyce |  | [4300](https://www.gutenberg.org/ebooks/4300) | 2026-11-10 | 265,200 |
| The Woman in White, by Wilkie Collins |  | [583](https://www.gutenberg.org/ebooks/583) | 2026-11-10 | 247,100 |

The file of Don Quixote includes the translator's preface and his notes.

### Short books

| Book | Translator | Gutenberg ebook | Downloaded | Words |
|---|---|---|---|---|
| The Yellow Wallpaper, by Charlotte Perkins Gilman |  | [1952](https://www.gutenberg.org/ebooks/1952) | 2026-11-10 | 6,100 |
| The Legend of Sleepy Hollow, by Washington Irving |  | [41](https://www.gutenberg.org/ebooks/41) | 2026-11-10 | 12,200 |
| Bartleby, the Scrivener, by Herman Melville |  | [11231](https://www.gutenberg.org/ebooks/11231) | 2026-11-10 | 14,500 |
| Anthem, by Ayn Rand |  | [1250](https://www.gutenberg.org/ebooks/1250) | 2026-11-10 | 19,200 |
| The Importance of Being Earnest, by Oscar Wilde (a play) |  | [844](https://www.gutenberg.org/ebooks/844) | 2026-11-10 | 20,700 |
| Daisy Miller, by Henry James |  | [208](https://www.gutenberg.org/ebooks/208) | 2026-11-10 | 21,500 |
| Metamorphosis, by Franz Kafka | David Wyllie | [5200](https://www.gutenberg.org/ebooks/5200) | 2026-11-10 | 22,000 |
| Carmilla, by Joseph Sheridan Le Fanu |  | [10007](https://www.gutenberg.org/ebooks/10007) | 2026-11-10 | 28,200 |
| The Call of the Wild, by Jack London |  | [215](https://www.gutenberg.org/ebooks/215) | 2026-11-10 | 31,900 |
| Ethan Frome, by Edith Wharton |  | [4517](https://www.gutenberg.org/ebooks/4517) | 2026-11-10 | 34,800 |
| Flatland, by Edwin A. Abbott |  | [201](https://www.gutenberg.org/ebooks/201) | 2026-11-10 | 34,900 |
| Candide, by Voltaire | not named in the file | [19942](https://www.gutenberg.org/ebooks/19942) | 2026-11-10 | 35,900 |
| Siddhartha, by Hermann Hesse | not named in the header of the file | [2500](https://www.gutenberg.org/ebooks/2500) | 2026-11-10 | 39,200 |
| The Thirty-Nine Steps, by John Buchan |  | [558](https://www.gutenberg.org/ebooks/558) | 2026-11-10 | 41,100 |
| The Turn of the Screw, by Henry James |  | [209](https://www.gutenberg.org/ebooks/209) | 2026-11-10 | 42,900 |
| The Island of Doctor Moreau, by H. G. Wells |  | [159](https://www.gutenberg.org/ebooks/159) | 2026-11-10 | 43,800 |
| Notes from the Underground, by Fyodor Dostoyevsky | Constance Garnett | [600](https://www.gutenberg.org/ebooks/600) | 2026-11-10 | 44,300 |
| Peter Pan (Peter and Wendy), by J. M. Barrie |  | [16](https://www.gutenberg.org/ebooks/16) | 2026-11-10 | 47,300 |
| The Invisible Man, by H. G. Wells |  | [5230](https://www.gutenberg.org/ebooks/5230) | 2026-11-10 | 49,000 |
| Herland, by Charlotte Perkins Gilman |  | [32](https://www.gutenberg.org/ebooks/32) | 2026-11-10 | 53,100 |
| The Man Who Was Thursday, by G. K. Chesterton |  | [1695](https://www.gutenberg.org/ebooks/1695) | 2026-11-10 | 58,300 |
| The War of the Worlds, by H. G. Wells |  | [36](https://www.gutenberg.org/ebooks/36) | 2026-11-10 | 60,400 |
| The Awakening, and Selected Short Stories, by Kate Chopin (the novel and the stories) |  | [160](https://www.gutenberg.org/ebooks/160) | 2026-11-10 | 64,300 |
| A Room with a View, by E. M. Forster |  | [2641](https://www.gutenberg.org/ebooks/2641) | 2026-11-10 | 67,300 |
| Three Men in a Boat, by Jerome K. Jerome |  | [308](https://www.gutenberg.org/ebooks/308) | 2026-11-10 | 67,300 |
| White Fang, by Jack London |  | [910](https://www.gutenberg.org/ebooks/910) | 2026-11-10 | 72,300 |
| The Picture of Dorian Gray, by Oscar Wilde |  | [174](https://www.gutenberg.org/ebooks/174) | 2026-11-10 | 79,200 |

## The King James Bible

The file is Gutenberg ebook [10](https://www.gutenberg.org/ebooks/10), "The King James Version of the Bible", downloaded on 2026-11-10. The file has a verse number before each verse ("1:1"). A verse number is a piece of the form digits, colon, digits. The counts below leave these pieces out. All other rules are those of "Method".

| What | Count |
|---|---|
| The file with its verse numbers | 821,500 words |
| Verse numbers | 31,102 |
| The file without its verse numbers | 790,400 words |
| The Old Testament, without verse numbers | 609,400 words |
| The New Testament, without verse numbers | 180,600 words |

The count of a testament or of a book starts at its heading and ends before the next heading. The contents list at the start of the file (about 400 words) is in the count of the file only.

| Book (the heading of the file) | Words |
|---|---|
| The First Book of Moses: Called Genesis | 38,300 |
| The Second Book of Moses: Called Exodus | 32,700 |
| The Third Book of Moses: Called Leviticus | 24,500 |
| The Fourth Book of Moses: Called Numbers | 32,900 |
| The Fifth Book of Moses: Called Deuteronomy | 28,400 |
| The Book of Joshua | 18,900 |
| The Book of Judges | 19,000 |
| The Book of Ruth | 2,600 |
| The First Book of Samuel | 25,100 |
| The Second Book of Samuel | 20,600 |
| The First Book of the Kings | 24,500 |
| The Second Book of the Kings | 23,500 |
| The First Book of the Chronicles | 20,400 |
| The Second Book of the Chronicles | 26,100 |
| Ezra | 7,400 |
| The Book of Nehemiah | 10,500 |
| The Book of Esther | 5,600 |
| The Book of Job | 18,100 |
| The Book of Psalms | 42,700 |
| The Proverbs | 15,000 |
| Ecclesiastes | 5,600 |
| The Song of Solomon | 2,700 |
| The Book of the Prophet Isaiah | 37,000 |
| The Book of the Prophet Jeremiah | 42,700 |
| The Lamentations of Jeremiah | 3,400 |
| The Book of the Prophet Ezekiel | 39,400 |
| The Book of Daniel | 11,600 |
| Hosea | 5,200 |
| Joel | 2,000 |
| Amos | 4,200 |
| Obadiah | 700 |
| Jonah | 1,300 |
| Micah | 3,200 |
| Nahum | 1,300 |
| Habakkuk | 1,500 |
| Zephaniah | 1,600 |
| Haggai | 1,100 |
| Zechariah | 6,400 |
| Malachi | 1,800 |
| The Gospel According to Saint Matthew | 23,700 |
| The Gospel According to Saint Mark | 15,200 |
| The Gospel According to Saint Luke | 25,900 |
| The Gospel According to Saint John | 19,100 |
| The Acts of the Apostles | 24,300 |
| The Epistle of Paul the Apostle to the Romans | 9,400 |
| The First Epistle of Paul the Apostle to the Corinthians | 9,500 |
| The Second Epistle of Paul the Apostle to the Corinthians | 6,100 |
| The Epistle of Paul the Apostle to the Galatians | 3,100 |
| The Epistle of Paul the Apostle to the Ephesians | 3,000 |
| The Epistle of Paul the Apostle to the Philippians | 2,200 |
| The Epistle of Paul the Apostle to the Colossians | 2,000 |
| The First Epistle of Paul the Apostle to the Thessalonians | 1,800 |
| The Second Epistle of Paul the Apostle to the Thessalonians | 1,000 |
| The First Epistle of Paul the Apostle to Timothy | 2,300 |
| The Second Epistle of Paul the Apostle to Timothy | 1,700 |
| The Epistle of Paul the Apostle to Titus | 900 |
| The Epistle of Paul the Apostle to Philemon | 400 |
| The Epistle of Paul the Apostle to the Hebrews | 6,900 |
| The General Epistle of James | 2,300 |
| The First Epistle General of Peter | 2,500 |
| The Second General Epistle of Peter | 1,600 |
| The First Epistle General of John | 2,500 |
| The Second Epistle General of John | 300 |
| The Third Epistle General of John | 300 |
| The General Epistle of Jude | 600 |
| The Revelation of Saint John the Divine | 12,000 |

## The parts of War and Peace

The file is Gutenberg ebook [2600](https://www.gutenberg.org/ebooks/2600), translated by Louise and Aylmer Maude, downloaded on 2026-11-10. It has fifteen books and two epilogues. The count of a part starts at its heading ("BOOK ONE: 1805") and ends before the next heading. A chapter is a line that starts with "CHAPTER". The title and the contents list before "BOOK ONE: 1805" have about 800 words. The file has 365 chapters and 565,400 words.

| Part (the heading of the file) | Chapters | Words |
|---|---|---|
| BOOK ONE: 1805 | 28 | 48,100 |
| BOOK TWO: 1805 | 21 | 40,600 |
| BOOK THREE: 1805 | 19 | 44,200 |
| BOOK FOUR: 1806 | 16 | 23,600 |
| BOOK FIVE: 1806 - 07 | 22 | 33,800 |
| BOOK SIX: 1808 - 10 | 26 | 33,500 |
| BOOK SEVEN: 1810 - 11 | 13 | 22,900 |
| BOOK EIGHT: 1811 - 12 | 22 | 31,100 |
| BOOK NINE: 1812 | 23 | 38,000 |
| BOOK TEN: 1812 | 39 | 65,000 |
| BOOK ELEVEN: 1812 | 34 | 52,100 |
| BOOK TWELVE: 1812 | 16 | 24,400 |
| BOOK THIRTEEN: 1812 | 19 | 20,300 |
| BOOK FOURTEEN: 1812 | 19 | 20,700 |
| BOOK FIFTEEN: 1812 - 13 | 20 | 24,400 |
| FIRST EPILOGUE: 1813 - 20 | 16 | 24,300 |
| SECOND EPILOGUE | 12 | 17,700 |
