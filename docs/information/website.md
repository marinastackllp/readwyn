# The website readwyn.com

Read this file if you change a page of the website, the manual, a blog post, the acknowledgements, or the hosting, or if you publish a book list or add a source of books.

The website is a static Zola site in `site/`. `site/templates/` holds the pages: `landing.html`, `features.html`, `download.html`, and the templates of the manual and the blog. `site/content/help/` holds the manual, `site/content/blog/` the blog posts, `site/data/` the tables that the pages read, and `site/static/js/` the scripts. `site/config.toml` holds the settings.

`tools/site` is the command for each task: build, serve, check, measure, and make assets. Its header lists the commands. It starts the crate `ryn-site` in `tools/site-tools/`. More rules for the pages are tests in `tools/repo-rules/tests/documents.rs`.

Cloudflare Pages builds and hosts the site. `infrastructure/landing-page/index.ts` declares its resources, and `infrastructure/pulumi` runs Pulumi with the account of Readwyn. `.github/workflows/site-release.yml` starts the build that makes scheduled posts live.

## Privacy and decisions of the owner

- readwyn.com must set no cookie and load no analytics and no script or font from another host, because `site/content/privacy.md` promises no cookies and no analytics. Never enable Cloudflare Web Analytics or any other dashboard feature that injects a script or a cookie. No check catches this.
- An image on the website must never show the books or covers of the owner. Use only captures over the sample library. Open every new image and look at it before you commit it.
- `go_live_at = "2126-01-01T00:00:00Z"` in a blog post is deliberate: the post is finished, but it waits for a decision of the owner. Do not release it on your own. After the owner decides, set a real `go_live_at` and set `date` to the same day.
- Ask the owner before you download a book from Project Gutenberg to count its words for `site/data/blog-word-counts.md`.

## Claims and copy on each page

- The pages and the manual must not claim more than the app does. Before you write a claim (a feature, a platform, a price, a number of users, a comparison), confirm it in the code of the app or in `README.md` (licence, issues, build command). For a claim of the manual, the documents of the repository are a source too. If you cannot confirm the claim, leave it out.
- Before changed website text goes live, someone other than its writer must review it and compare every claim with its source.
- If a page names a label, a menu path, a file name, or a command, copy it exactly from the app (`locales/en/`) or the tool. No check compares the labels and menu paths of the pages with the app.
- Copy is plain: one concrete benefit that a user notices for each feature, no slogans, no bookish ornament, and no three-part list where one statement does the work. `ryn-site style` checks only the blog posts, so check the other pages by eye.

## The landing page

- Keep the e-reader section of `site/templates/landing.html` (`sync-h`) generic: its text names no e-reader brand or model. It links to `/e-readers/`, the page that gives the support of each device and firmware.
- In `site/templates/landing.html`, name calibre only in the list of the other features ("And the rest of it"), never in a headline or in another section.
- A live screen in `site/templates/live.html` shows the exact strings of the app. Do not reword a label for the website. If a string of the app changes, change the live screen too.
- If the selection, the popovers, the notes, or Listen of the app's reader change, make the same change in `site/static/js/page.js`. The landing page has its own copy of this behaviour, and no check compares the two.
- After a change to Listen of the landing page (`load` in `site/static/js/page.js`), test it on the deployed site too. Cloudflare Pages ignores `Range` requests, but a local server can answer them, so a sound that works locally can fail in Safari on the live site.
- `tools/site check` loads a page but presses nothing on it. After a change to the landing page, also operate it in headless Chrome at widths of 1440, 768, and 390 px: open every book, select text, highlight, add and delete a note, and listen. The content below must stay in its place. Send touches with `Input.dispatchTouchEvent`.

## Layout, speed, and the checks to run

- Each page must work at a width of 375 px, and the page itself must not scroll sideways. A wide table or code block of a post can scroll inside its own box. `tools/site check` opens only five pages, so look at the other pages (for example `/features/`, `/help/`, `/e-readers/`) at 375 px yourself.
- If you change a template, the CSS, the fonts, or an image above the fold, run `tools/site vitals` before you finish. No gate runs it. The run fails if a page misses the limits in `tools/site-tools/src/vitals.rs`.
- Put a script of a page into a file of `site/static/js/` and load it with `defer`. A large inline script makes the HTML larger and delays the first paint in the Lighthouse simulation. Only a very small script, such as the blog filter, stays inline.
- If you change a template or a post, run `tools/site seo` yourself. No gate starts it: neither `tools/land` nor the Cloudflare build does. After a deployment, run `tools/site seo --live https://readwyn.com`.

## The manual

These rules apply to the pages in `site/content/help/`.

- Use the manual for what a user cannot see in the app: the effect of an action on books and notes, the side that a sync keeps, and the data that never leaves the computer. Do not describe a screen that is clear without help.
- If a key or a behaviour is not the same on macOS, Windows, and Linux, the page must state it for each of the three systems.
- Call one thing by one name on all pages, and write each label exactly as the app shows it. Join the parts of a menu path with " › ".
- Put the steps in a numbered list. No step has more than two sentences. `a_page_of_the_manual_gives_at_most_seven_steps` checks only the number of steps.
- If you run `tools/site help` without a folder of captures, run `tools/readwyn-linux box build` first. The capture step uses the binary that the desktop VM already has, and it does not build a new one.
- The Linux screenshots in the manual are temporary. The Mac App Store build is the main build, so macOS captures from `tools/readwyn-vm capture` are to replace them, with the same `HELP_SCREENS`. `tools/site help` without a folder still captures on Linux.

## Write and review a blog post

- Choose the subject of each post from a real search. A post in a topic with a `feature` (`site/content/blog/_index.md`) answers what a Readwyn user searches for. A post in a topic without one answers what any reader of e-books searches for.
- Five review rounds of a post must be real reviews by reviewers who did not write the post. The writer never fills in `extra.reviewed` or `extra.review_rounds`. The one who applies the corrections of a round sets them to the date and the round number, and sets `draft = false` only after round five. The test in `tools/repo-rules` sees only the values, not who reviewed.
- If a post gives the word count of a public-domain book, link the page of that book on Project Gutenberg, and name the translator of a translation. The test `a_word_count_of_a_post_is_a_count_of_the_table` skips a post that has no link to gutenberg.org.
- If a post turns a word count into hours, use only the reading speeds that the post `reading-speed-words-per-minute` gives (250, 300, and 350 words a minute), so that all posts agree.

## Release, change, and merge blog posts

- No page of `site/` may link to a post that is not live yet. The test in `tools/repo-rules` compares only posts with posts, and a plain `tools/site seo` builds the future posts too, so neither finds such a link in `site/content/support.md`, the manual, or a template. To test a release day early, run `SITE_NOW=<time> tools/site build`, then `cargo run -p ryn-site -- seo site/public`: it reports the broken links.
- If you change a post that is already live, set `updated` in its front matter to the day of the change and leave `date` as it is. No check reports a missing `updated`.
- Keep one post for each question of a reader. If two or more posts answer the same question, merge them: move their useful facts into the strongest post and remove the other files from `site/content/blog/`.
- If you merge posts into a post that is not live yet (`extra.go_live_at` in the future), publish the redirects of `site/static/_redirects` and that post in the same build. Otherwise the old addresses, which are live, lead to a missing page. No check finds this.
- Never give a new post a slug that `site/static/_redirects` already sends to another post. The old address redirects permanently, and no check finds the clash.
- The owner registers `https://readwyn.com` and its `sitemap.xml` in Google Search Console and Bing Webmaster Tools. A DNS TXT record in the Cloudflare zone proves the ownership, and Bing can import the site from Search Console. After a batch of new posts goes live, look in both services: the sitemap must be read, and each page must be indexed or queued without an error.

## The data of the acknowledgements

- If a change touches the dependencies in `Cargo.lock`, run `tools/site crates` and put the new `site/data/crates.csv` and `site/data/vendored.csv` in the same commit. `tools/land` does not catch stale files; only `tools/site seo` does.
- `site/data/tools.csv` names only programs that a script, a documented command, a test, or a check of the repository uses now. If the project starts or stops using such a program, add or delete its row by hand. No check compares the list with the use.
- `site/data/tools.csv` leaves out operating systems and the commands that come with a system, for example `git`, `curl`, `bash`, `sqlite3`, and `hdiutil`.
- Before you fill the `license` column of `site/data/tools.csv`, confirm the licence in the licence file or on the site of that project. If you cannot confirm it, keep the column empty; never guess.

## Hosting and downloads

- The Zola of Cloudflare's builder (`zolaVersion` in `index.ts` and `Pulumi.yaml` of `infrastructure/landing-page/`, 0.23.6) must match the Zola that the site is written for, Zola 0.23. If you move the site to another Zola, change `zolaVersion` too.
- `files_url` in `site/config.toml` stays empty until the packages of a release are in the R2 bucket. Then set it by hand to the output `downloadsUrl` of `infrastructure/landing-page`, without a slash at the end. No script does this step, and until then the download page shows "Not yet available".
- The Cloudflare token of `infrastructure/landing-page` is the secret `cloudflare:apiToken` of the stack (`../pulumi config set --secret`). A replacement token needs these edit permissions: on the account, Cloudflare Pages and Workers R2 Storage; on the zone `readwyn.com`, DNS, single redirects (dynamic redirects), Cache Rules, and Zone WAF (for the rate limit). It also needs Zone Read.
- Cloudflare has no API that gives its Pages GitHub app access to a repository. Before `infrastructure/landing-page` can make a Pages project for a repository, a person must authorize the app in the Cloudflare dashboard (Workers & Pages, Create, Pages, Connect to Git), select the repository, and leave the dialog before it creates a project.

## The sources of books and their book lists

The app downloads books from its sources (`crates/ryn-book-sources/src/sources.rs`). A source has a book list on a server. The book list of Readwyn Classics is `/book-lists/readwyn-classics.json` on `downloads.readwyn.com`, and its EPUB files and covers are `/books/<sha256>`.

To publish a book list of Readwyn Classics:

1. Get the word of the owner. A new or corrected book, and a removed entry, each need it.
2. Write a text file LIST with the absolute path of one EPUB file on each line. LIST names all books of the source, not only the new ones: an entry that LIST does not name leaves the book list.
3. Run `cargo run --release -p ryn-publish-books -- build LIST OUT`. OUT is a folder outside the repository.
4. On the Mac of the owner, run `cargo run --release -p ryn-publish-books -- upload OUT`. If the command stops, run it again: it uploads only the files that the bucket does not have. If the new list removes entries on purpose, add `--remove-entries`.

- Each field of an entry comes from the EPUB file. To correct a field, correct the EPUB file. The year comes from `dc:date`, which must be the year of the first publication of the work and not of the e-book. Without `dc:date`, `build` prints a note and the entry has no year.
- The ID of an entry comes from the unique identifier of the EPUB file. A corrected file must keep that identifier. If it does not, the app shows it as a new book, and the entry gets a new `added` day.
- Do not open an address `/books/<sha256>` before its file is in the bucket. The cache rule of `/books/` has no exception for an error, so the server can keep the answer 404 for a year.
- `upload` deletes no file of the bucket. A file that no entry names any more stays there.

To add a source:

1. Add a row to `crates/ryn-book-sources/src/sources.rs`. Never change the `id` of a row later: the cache and the saved queue of each user hold it.
2. If the book list of the source has another format, add a reader beside `crates/ryn-book-sources/src/list.rs`. Pass each entry through `check_entry`.
3. Ask the owner for a new name of the page: with one source, the page has the name of that source and shows no choice of sources.
4. Name the host of the source in `site/content/privacy.md`.
5. If the files of the source are on `downloads.readwyn.com` in another folder than `/books/`, add that folder to `hashedPaths` in `infrastructure/landing-page/index.ts`.

## Move readwyn.com to another GitHub repository

1. Create a second Pages project outside the stack, with a new name and the settings of the resource `site` in `infrastructure/landing-page/index.ts`. Save the address of its deploy hook as `CF_PAGES_DEPLOY_HOOK` in the new repository, run the workflow "Site release", and check `<project>.pages.dev` against the live site before you touch the domain.
2. Detach the apex domain and `www` from the old project before you attach them to the new one. Then change both DNS records to `<project>.pages.dev`. Expect an outage of about one minute.
3. Bring the stack of `infrastructure/landing-page` up to date with imports of the project, both custom domains, and the changed DNS records. Delete the old Pages project only when `infrastructure/pulumi preview` reports no change.
