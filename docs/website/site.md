# The website

This document gives the rules of the website readwyn.com. The source is in `site/`. The site is static. Zola 0.23 builds it.

## Pages

| Address | Source | What it is |
|---|---|---|
| `/` | `site/templates/landing.html`, `site/content/_index.md` | The landing page: the title, the story (one window of the app that the scroll drives through six steps, "The story of the landing page"), the 3D library, the other features, the note for people who come from calibre, and the download buttons. |
| `/features/` | `site/templates/features.html`, `site/content/features.md` | Each feature in detail, in three parts: the library, the reader, and e-readers and other computers. The ids of the features (`#library`, `#kobo`, …) are the addresses that the posts link to. |
| `/download/server/` | `site/static/_redirects` | A permanent redirect (301) to `/download/#server`. `/download/server` without the slash has the same redirect. The server part of `/linux/latest.json` names `/download/server`. `site/content/download/server.md` makes a page with the same redirect for a local server. That page is `hidden` ("Known traps of Zola", "Out of the sitemap"). |
| `/acknowledgements/` | `site/templates/acknowledgements.html`, `site/content/acknowledgements.md`, `site/data/` | What the app uses from other people, and the tools that build, package, and test it, with their licences. See "Acknowledgements". |
| `/privacy/` | `site/templates/text.html`, `site/content/privacy.md` | The privacy policy, short and general: what stays on the computer, and for what Readwyn uses the internet. The App Store listing links to it. Each claim comes from `docs/security.md`, `docs/engine/server.md`, `docs/storage.md`, `docs/platforms/linux.md`, `docs/features.md`, `docs/reading/listening.md`, `docs/reading/dictionaries.md`, or "Hosting". The footer of each page links to it. |
| `/help/`, `/help/<slug>/` | `site/templates/help.html`, `site/templates/help-page.html`, `site/content/help/` | The user manual: a page for each task of a reader. See "The manual". |
| `/support/` | `site/templates/text.html`, `site/content/support.md` | The support page: the contact address `contact@marinastackllp.com`, what to put in a message, the link to the manual, and the guides of the blog. The App Store listing links to it. The footer of each page links to it. |
| `/e-readers/` | `site/templates/e-readers.html`, `site/content/e-readers.md`, `site/data/e-readers.toml` | The support list of the e-readers. The comment of the template gives the list, its states, and its columns. It shows the lists of `docs/devices/kobo.md` and `docs/devices/kindle.md` ("Support by firmware"), and each claim comes from them. If a support list changes, change the page in the same commit. The landing page stays generic: the chapter "Sync with your e-reader" names no device and links to this page. |
| `/linux/latest.json` | `site/templates/latest.json` | The update document of the Linux app (`docs/platforms/linux.md`, "Updates"). |
| `/sitemap.xml`, `/robots.txt` | Zola | The sitemap of every public page, and the robots file that allows crawling and names the sitemap. |
| `/404.html` | `site/templates/404.html` | The page of an address that does not exist. The host answers with the status 404. |
| `/voices/espeak-ng/<version>/espeak-ng-data/…` | `site/static/voices/` | The data of espeak-ng that each download of voices of the app takes (`docs/reading/listening.md`, "Downloads"). `cargo run -p espeak-build -- site` writes the files and their table in `crates/ryn-tts/src/espeak_data.rs`. Its doc (`tools/espeak-build/src/main.rs`) gives the files, the rule that a published file never changes, and the cache. |
| `/voices/pronunciation/<n>/…` | `site/static/voices/` | The pronunciation data that a download of voices with English takes (`docs/reading/listening.md`, "Downloads"). `cargo run -p espeak-build -- site` writes the files and their table in `crates/ryn-tts/src/pronunciation_data.rs`. Its doc gives the files, the rule that a published file never changes, and the cache. |

The comment of `site/templates/latest.json` gives the feeds of a section, why `/linux/latest.json` is a feed, and its cache time. The update document must not change, because the Linux app reads it.

## The version

- The comment of `READWYN_VERSION` in `site/templates/base.html` gives the version of the pages: a build without it fails.
- The templates make the package names from the version. `the_download_page_names_the_packages_that_the_tool_makes` holds them to the names of `tools/make-linux-packages`.

## Commands

The guard `tools/agent-guard` holds the rule for `tools/site`. Only `tools/site` passes `READWYN_VERSION` ("The version"). The usage at the head of `tools/site` lists each command, what it does, and what it needs: `build`, `serve`, `check`, `vitals`, `assets`, `help`, `crates`, `share`, and `seo`.

- `tools/site help` without CAPTURES captures the screens of `HELP_SCREENS` in the Linux desktop VM (`tools/readwyn-linux box capture`, into `target/help-captures`), so run `tools/readwyn-linux box build` before it. See "The manual".
- `tools/site assets` needs `cwebp`, ImageMagick, and the Georgia, Times New Roman, and Arial files of macOS.
- `DRAFTS=1` builds the draft posts too (`zola build --drafts`). `DRAFTS` applies to `check`, `vitals`, and `seo`. To build the drafts with `tools/site build`, pass `--drafts`.

`tools/site check` needs Google Chrome and ImageMagick. The module doc of `tools/site-tools/src/check.rs`, `chrome_program`, `magick_program`, and `stack` give the programs, the screenshots, the JSON line of each, what `"ok": true` means, and the exit status.

## Design

- The site uses Quire: the tokens of `crates/ryn-ui/assets/design/tokens.json`, the accent Cobalt, Geist for the UI, and Literata for the text. `tools/site assets` writes `site/static/css/tokens.css`. Do not edit that file.
- The site follows `prefers-color-scheme`. Each capture and each lockup has a light and a dark file.
- The pages look like a book that the Readwyn reader sets: one sheet of `--reader-page`, Literata, a large roman numeral at the start of each chapter, drop caps, ornaments, and the captures as plates with a caption. The text does not name these elements of the page: no visible text calls a part of the page a "chapter", a "plate", a "part", or a "colophon". Each row of the contents has the hidden word "Chapter" (class `vh`) for screen readers.
- The landing page has this order: the title, the story (Add, Find, Read, Mark, Listen, Sync), the 3D library, the other features, the note "Coming from calibre?", and the last download buttons. The landing page names calibre only in that note.
- The page works from 375 px wide. Nothing scrolls sideways, also no part of a page.
- The logo follows `design/brand/README.md`: the cobalt lockup on the white page, the white lockup on the dark page.

## Text

- Each claim on a page comes from `docs/features.md`, `docs/platforms/linux.md`, `docs/platforms/windows.md`, `docs/engine/server.md`, or `README.md` (licence, issues, build command). Do not claim a feature, a platform, a price, a number of users, or a comparison that these documents do not give.
- App strings, menu paths, file names, and commands are verbatim: "Continue reading", "Match the Mac", "Settings › Other devices › Another device".
- The text is plain and concrete. Each feature says one thing that a user notices. Do not use slogans, decorative book words, or a list of three where one statement is enough.
- A reviewer that did not write the text reviews each change of the text before it goes live. The reviewer checks each claim against the documents.

## Captures

- Each feature on the landing page has a capture of the app. The captures come from `tools/readwyn-vm capture` and `tools/readwyn-linux capture` over the sample data of the design previews. They never show the owner's books or covers, and never the cover of a publisher (`docs/ui/design-assets.md`, "The covers of the sample books"). Look at each new image before its commit.
- To update the captures, run the two captures. Then run `tools/site assets MAC LINUX` with their output folders. `MAC_SCREENS` and `LINUX_SCREENS` of `tools/site-tools/src/assets.rs` list the screens that the pages show.
- Each edge of a phone crop falls in a margin of the app, not inside a line of text, a button, or a cover. If a crop of a screen cuts text on every side, show the whole capture.

## Performance

The site must keep good Core Web Vitals. `tools/site vitals` measures them in the lab with Lighthouse (`tools/site-tools/src/vitals.rs` gives the presets, the runs, and the limits: a kept run under 95, an LCP over 2.5 s, or a CLS over 0.1 fails). Run it after each change of a template, the CSS, the fonts, or an image above the fold.

- TBT stands in for INP in the lab. The landing page and the features page run `site/static/js/live.js` and `site/static/js/story.js` ("The story of the landing page"). The other pages run only the small inline filter of the blog index and the small inline choice of the system of `/acknowledgements/`.
- `tools/site vitals` measures only the performance. To measure the accessibility, the best practices, and the SEO too, run Lighthouse without `--only-categories`. With the mobile preset, the eight faces of the landing page and the features page, their HTML, and the style of their live screens make the LCP slower in the pessimistic estimate of Lighthouse.
- The local server compresses text with gzip, as the host does. Without compression, the page sizes and the times are wrong.

These rules keep the vitals good:

- **The styles are in the page.** The comment of the `<style>` element of `site/templates/base.html` gives the rule.
- **The scripts are files.** The comment over the scripts of `site/templates/landing.html` and `site/templates/features.html` gives the rule.
- **Small fonts.** `UNICODES`, `FEATURES`, `subset`, and `woff2` of `tools/site-tools/src/assets.rs` give the characters, the features, the subsetter, and the encoder.
- **Fallback faces with the metrics of the web fonts.** `SUPPLEMENTAL`, `FALLBACKS`, and `SAMPLE` of `tools/site-tools/src/assets.rs` give the faces. The swap to the web font then moves no line.
- **Font preloads at a low priority.** The component `font_preload` of `site/templates/components.html` and the block `fonts` of `site/templates/base.html` give the preloads of each page.
- **The logo is in the page.** The component `lockup_inline` of `site/templates/components.html` gives the rule.
- **The title image.** The landing page has no title image: the LCP is an element of the top bar (`lockup_inline` of `site/templates/components.html`), and the window of the story under the headline is HTML. If a page shows a title image, preload it at high priority only for screens wider than 600 px. On a phone, the headline is the LCP, and the image must not take the bandwidth of its fonts (a high priority made the LCP 0.75 s slower), so it loads at low priority. `the_title_image_takes_a_high_priority_only_on_a_wide_screen` of `tools/repo-rules` holds the priorities.
- **No image without its size.** `each_image_of_the_site_has_its_size` of `tools/repo-rules` holds the rule. Give a ratio as `aspect-ratio: 1280 / 800`.
- **Long caching.** The comment of `site/static/_headers` gives the hashed URLs, the folders that are cached for a year, and the exceptions.

## Search

Each public page must be found by a search for what it says. A public page is each page of the sitemap: every page but `404.html` and the redirect pages.

### Addresses

- The comments of the redirect of `www` in `infrastructure/landing-page/index.ts`, of `site/static/_headers`, and of `site/static/_redirects` give the canonical host, the address of the Pages project, and the permanent redirects. An address that went live never changes.
- A page address ends with `/`. The host redirects `/download` and `/download/index.html` to `/download/` (308).
- An address that does not exist answers with the status 404 and `404.html`, which has `noindex`.

### Links

- Each post links to `/download/` and to the feature of the features page that it names (`/features/#kobo`). The end of a post links to the download page, to the feature of its topic, and to the other posts of its topic. `tools/site seo` reports a post without a link to `/features/`, to a feature of it, or to a part of the landing page.
- Each page links to the blog in its top bar. The features page links to the posts of each feature after the text of the feature (`extra.posts` of `site/content/features.md`). A list can name a post before it is live: the line leaves out each post that the build does not have (a draft, or a post that is not live yet), and it shows only when one post of the list is in the build. A slug without its file in `site/content/blog/` fails the build.
- No internal link is broken. While `mac_app_store` or `files_url` of `site/config.toml` is empty, the download page shows "Not yet available" (and the Mac card "Not yet in the Mac App Store") instead of the link.

### The check

`tools/site seo` builds the site into `target/site-seo/` and runs `ryn-site seo` on the build. The module comment of `tools/site-tools/src/seo.rs` lists each item that it checks on each public page, on the build, and with `--live` on the live site.

Run `tools/site seo` after each change of a template or a post. Run it with `--live` after each deployment.

### Search Console and Bing Webmaster Tools

The owner registers `https://readwyn.com` in Google Search Console and in Bing Webmaster Tools and submits `https://readwyn.com/sitemap.xml` to both. Verify the site with a DNS TXT record in the zone `readwyn.com` (Cloudflare). Bing can import the site from Search Console. Check both after a batch of new posts: the sitemap is read, and each page is indexed or queued, with no errors.

## The manual

`/help/` is the user manual of Readwyn. Help › Readwyn Help of the app, and the button "Readwyn help" at the foot of Settings › Appearance on Linux and Windows, open it (`docs/features.md`, "Help and the introduction later"). The support page links to it.

- The comments of `site/templates/help.html` and `site/templates/help-page.html` give the index, the areas, the file of a page, and its front matter.

### The words of the manual

- The title of a page is the task in the words of a reader: "Send a book to your Kobo", not "The Send to device menu".
- A page uses the names that the app shows, verbatim, and the same name for the same thing on every page. A menu path is written with " › ": "Settings › Reading".
- A page about a key gives the key of each system: macOS, Windows, and Linux ("⌘F on a Mac, Ctrl+F on Windows and Linux").
- A page gives the steps as a numbered list, and each step in at most two sentences. A task that needs more steps is a fault of the app, not of the page: report it as a fault of the app.
- The manual explains what the app cannot show: what happens to the books and the notes, which side wins in a sync, what stays on the computer. It does not describe a screen that explains itself.
- Each claim comes from `docs/` ("Text"). Where the systems differ, the page says so for each system: macOS, Windows, and Linux.
- The manual is in English only, like the rest of the website.

### The screenshots of the manual

A page shows a capture of the app with the component `plate` of `site/templates/components.html`, as a post does, with `system="help"` and the size of the capture: `{{<plate screen="library" alt="…" caption="…" system="help" w={1280} h={800} />}}`. The screen is a capture screen of `crates/ryn-ui/tests/capture.rs` (`docs/platforms/linux.md`, "Captures of the screens"). The light and the dark capture are in `site/static/captures/help/`. A caption or an alt text has no straight double quote: use “ and ”. Zola 0.23 has no shortcodes in Markdown (Tera 2, "Known traps of Zola").

- `HELP_SCREENS` of `tools/site-tools/src/assets.rs` lists each screen that a page shows. Its doc comment gives `tools/site help`.
- The screenshots are captures of the Linux app. The Mac App Store build is the main build, so the captures of the macOS app (`tools/readwyn-vm capture`) will take their place with the same list of screens.

## The blog

The posts are in `site/content/blog/`, one Markdown file for each post. The file name is the slug of the address. A Readwyn post answers a search of a user of Readwyn: its topic has a feature of the features page (`feature` in `extra.topics` of `site/content/blog/_index.md`). A reading post answers a search of a reader of ebooks in general.

### A post

- These checks hold the form of a post: `each_post_has_the_front_matter_and_the_headings_of_a_post`, `no_post_names_a_feature_that_is_not_built`, `each_readwyn_post_gives_a_fact_that_only_readwyn_can_give`, `each_tag_of_the_blog_has_two_posts`, `a_post_links_to_no_post_that_goes_live_after_it`, and `ryn-site style` (`tools/site seo`), which holds the voice that a program can check.
- A new post has `draft = true`, and no `go_live_at`, `reviewed`, or `review_rounds`.
- Reviewers who did not write the post review it in five rounds. The applier of a round sets `extra.reviewed` to the date and `extra.review_rounds` to the number of the round. The applier of the fifth round sets `draft = false` (`a_live_or_scheduled_post_passed_its_review_rounds`).

### When a post goes live

A post can have a release time. The post goes live at the first production build after that time. No file changes on the day.

- **The field and the line.** The module doc of `tools/site-tools/src/style.rs` gives the form of `extra.go_live_at` and of its line, and the rule of `date`. The comments of `not_live` and `live_config` of `tools/site` give the build without the posts that are not live, and why the rule is in the shell script. A post without `go_live_at` is live when it has `draft = false`.
- **The build.** `tools/site build` leaves out each post whose `go_live_at` is later than the time of the build. It writes `site/config.live.toml` (git ignores it): `site/config.toml` with one pattern `**/<file name>` in `ignored_content` for each such post. Zola then builds no page for the file and lists it in no section, in no feed, and not in the sitemap.
- **The exception.** A check of `tools/repo-rules` says that a shell script only starts a Rust program. The rule of the build is an exception: it is in the shell script `tools/site` (the function `not_live`), not in `ryn-site`, because Cloudflare's builder has Zola and no Rust.
- **The other commands.** `tools/site seo`, `tools/site serve`, `tools/site check`, and `tools/site vitals` build every post with `draft = false`, also a post that is not live. `tools/site seo --live` leaves out the posts that are not live, because it compares the build with the live site.
- **`draft` and `go_live_at`.** `draft` stays the switch of the review. A post with a `go_live_at` in the past and `draft = true` is not live.
- **Links.** A page that is live must not link to a post that is not live. A post links only to posts whose `go_live_at` is not later than its own (`a_post_links_to_no_post_that_goes_live_after_it` of `tools/repo-rules`). To check a release day before it comes, build with `SITE_NOW` ("Commands") and run `ryn-site seo` on the build: it reports each internal link that does not exist.
- **The trigger.** The comments of `.github/workflows/site-release.yml` give the schedule and the deploy hook. A `go_live_at` is therefore 13:00 UTC on a Tuesday or a Friday.
- **Late runs.** GitHub can start a scheduled run hours late, or drop it if the load is high. For this reason, the workflow has two fallback schedules on the same days: 15:37 UTC and 19:37 UTC. A fallback build after a release build changes nothing. If no run started on a release day, start one with `gh workflow run site-release.yml`.
- **A change after the release.** A post that changes after it is live gets `updated` in its front matter. Its `date` stays.
- **A held post.** A post that waits for a decision of the owner has a `go_live_at` far in the future (`"2126-01-01T00:00:00Z"`). To release it, give it a new `go_live_at` and the `date` of that day.

### Merged posts

If several posts answer one need, they become one post. The post that stays takes the useful facts of the others. The others go.

- Move the file of each merged post out of `site/content/blog/`. Its address went live, so it must keep working ("Addresses"): add two lines to `site/static/_redirects` for each merged post, the address without and with the final `/`, each with a permanent redirect (301) to the post that stays.
- Change each link to a merged post in `site/` to the post that stays, also the lists of `site/content/_index.md`. If one part of the post that stays answers the link, link the anchor of its heading (`/blog/what-is-an-epub-file/#epub-2-or-epub-3`). Change the link text if it gives the old title.
- Do not use a merged slug again for a new post.
- If the post that stays is held ("When a post goes live"), it goes live in the same build as the redirects.

### Word counts in a post

A post gives a word count of a public-domain book only if the table `site/data/blog-word-counts.md` has the count. That file gives the method (the plain-text file of Project Gutenberg, the text between Gutenberg's start line and end line, split at spaces, at dashes, and at double hyphens, rounded to the nearest hundred), so the counts of all posts agree.

- To give a count of a new book, count it by the method and add its row to `site/data/blog-word-counts.md` first. A download from Project Gutenberg needs the approval of the owner.
- The post links the Gutenberg page of each counted book and names the translator.
- A post that gives hours uses the reading speeds that `reading-speed-words-per-minute` cites.
- `a_word_count_of_a_post_is_a_count_of_the_table` (`tools/repo-rules/tests/documents.rs`) fails on a count of hundreds that the table does not have.

## Acknowledgements

`/acknowledgements/` lists what the app uses from other people. "About Readwyn" in the app links to `https://readwyn.com/acknowledgements/` (`crates/ryn-ui/src/about.rs`). The footer of each page links to it.

- **Typefaces**, **Rust crates**, **Programs**, and **Voices and data.** The comment of `site/templates/acknowledgements.html` and the module doc of `tools/site-tools/src/crates.rs` give them.
- **The switch.** The reader chooses a system (macOS, Linux, or Windows), and the lists of the crates show the crates of that system. The comment of `site/templates/acknowledgements.html` gives the switch, its start, and the page without a script or without CSS.
- **Tools.** `site/data/tools.csv`, written by hand: the programs that the app does not link and that the project uses to build, package, test, or check it, with a link to the page of the project, what it is used for, and its licence. See "The tools".

`tools/site crates` writes `crates.csv` and `vendored.csv`. Do not edit them. Run it after each change of the dependencies (`Cargo.lock`), and commit the data files with the change. `tools/site seo` fails while one of these two files is not up to date.

- The data files are the same on each system that runs `tools/site crates`. The module doc of `tools/site-tools/src/crates.rs` gives the systems, their targets, the host that builds them, and the crates of the kind `build`. The module doc of `tools/site-tools/src/resolve.rs` gives the graph of the crates of a target on a host.

### The tools

- List a program that the project really uses: a script of `tools/`, a command of a topic document (`docs/process.md`, "Documents"), or a test or a check of the repository (`docs/build-and-test.md`, "Run the tests"). Remove a program when the project stops using it.
- Do not list the operating systems or the standard commands of a system (`git`, `curl`, `bash`, `sqlite3`, `hdiutil`).
- State a licence only if you checked it in the licence file or on the page of the project. If you could not check the licence, leave the field empty.
- A tool can have a licence that is not an open-source licence (Tart, Xcode, Google Chrome). Name it as its project does.
- the clean-room rule (`docs/clean-room/README.md`) applies to a tool that Readwyn re-implements: read its licence and its front page, never its source code.

## Hosting

Cloudflare Pages hosts and builds the site. The Pulumi project `infrastructure/landing-page` (TypeScript) makes every Cloudflare resource except the zone.

The site sets no cookie and loads no analytics and no third-party script: the fonts are on readwyn.com, and the only scripts are the structured data, the search of the blog, the choice of the system of `/acknowledgements/`, and the motion of the landing page and the features page (`site/static/js/`). `/privacy/` says so. Do not turn on Cloudflare Web Analytics or another feature of the dashboard that adds a script or a cookie.

### What the Pulumi project makes

`infrastructure/landing-page/index.ts` makes the resources. Its comments give each one, also what the bucket `downloads` holds, the caching, and the limits of the rate limiting rule. Its stack config and its outputs are at its head and its foot.
- The rate limiting rule blocks an address for 10 s (429). The app waits 10 s after a 429 and asks again, at most 3 times for a file (`BUSY_TRIES`, `crates/ryn-host/src/downloads.rs`; `docs/security.md`).

`infrastructure/pulumi` runs `pulumi` with the Pulumi Cloud account of Readwyn: its head comment gives the account, the keychain, the stack file, and the ways to run it. The stack file `Pulumi.prod.yaml` is in the private repository (`docs/build-and-test.md`, "The private files"), not in this one. The guard `tools/agent-guard` holds the rules of Pulumi.

### The build

Cloudflare's builder (build image v3) builds each push:
- The comments of the project `site` of `infrastructure/landing-page/index.ts` give the production deployments and the previews, and the build watch paths. The build leaves out the posts that are not live ("When a post goes live"). The comments of `.github/workflows/site-release.yml` give the deploy hook.
- The owner makes the deploy hook in the dashboard and stores its address as the secret `CF_PAGES_DEPLOY_HOOK` of the GitHub repository.
- `ZOLA_VERSION` (the stack config `zolaVersion`, 0.23.6) chooses the Zola of the build image. Keep it at the Zola that this document names.
- Cloudflare Pages reads the cache headers from `site/public/_headers` and serves `404.html` for an unknown address.

### Set up the stack

1. The zone `readwyn.com` must exist in the Cloudflare account. If the domain is registered elsewhere, add the zone in Cloudflare and set the name servers of the registrar to the ones that Cloudflare gives.
2. Give the GitHub app of Cloudflare Pages access to `marinastackllp/readwyn`. Its OAuth step has no API. In the dashboard, open Workers & Pages › Create › Pages › Connect to Git, install the app for `marinastackllp`, choose the repository, and stop before you create a project.
3. Make a Cloudflare API token for Pulumi with these permissions: Account: Cloudflare Pages Edit and Workers R2 Storage Edit; Zone (`readwyn.com`): Zone Read, DNS Edit, the edit permission of single redirects (dynamic redirects), Cache Rules Edit, and Zone WAF Edit (the rate limiting rules).
4. Make the Pulumi Cloud account of Readwyn (app.pulumi.com, with another e-mail address or GitHub account than the one of the employer). In it, make an access token (the avatar › Personal access tokens). Store the token in the keychain with the command of the head comment of `infrastructure/pulumi`.
5. Make an empty stack file in the clone of the private repository: `infrastructure/pulumi` stops without it. `infrastructure/pulumi whoami` must then print the user of the Readwyn account.
6. Run these commands (`pulumi up` runs only if the owner asks):
   ```bash
   cd infrastructure/landing-page
   npm ci
   ../pulumi stack init prod
   ../pulumi config set accountId <Cloudflare account ID>
   ../pulumi config set --secret cloudflare:apiToken <token of step 3>
   ../pulumi up
   ```
7. Commit and push the stack file in the clone.
8. For the first build, push a change of `site/`, or retry the latest deployment in the dashboard.

`npm run check` in `infrastructure/landing-page` type-checks the program without credentials.

### Another repository for the site

A Pages project keeps the ID of its GitHub repository. The API of Cloudflare ignores a change of the ID. To build the site from another repository:

1. Make a second Pages project with another name and the same settings (`pagesProject` in `infrastructure/landing-page/index.ts`). Make its deploy hook, and store the address as the secret `CF_PAGES_DEPLOY_HOOK` of the new repository. Start the workflow "Site release", and compare the pages at `<project>.pages.dev` with the live site.
2. Remove the domain and `www` from the old project, add them to the new project, and point the two DNS records at `<project>.pages.dev`. The site gives errors for about one minute.
3. Import the new project, the two domains, and the changed records into the stack, until `infrastructure/pulumi preview` shows no change. Then delete the old project.

### The packages

The download page links to `<files_url>/<file name>` (`site/config.toml`). When the packages of a release are in the bucket, set `files_url` to the output `downloadsUrl` (`https://downloads.readwyn.com`).

## The story of the landing page

- **The pieces.** `site/templates/flow.html` has the window of the story (component `flow_story`). `site/templates/live.html` has the live screens of the app (components `live_*`) and `library_still`. `site/static/js/live.js` draws each screen at a time (`ReadwynLive.drive`, `ReadwynLive.flow`). `site/static/js/story.js` maps the scroll to the place of the story, from -0.62 to 5.4 in steps, and to the place of the window. `site/static/css/story.css` has the layout and the motion, and `site/static/css/shell.css` has the top bar and the footer of every page.
- **Live screens, not images.** The screens are HTML in the tokens of Quire (`site/static/css/quire.css`, scope `.qz`). A screen keeps the strings of the app verbatim.
- **The choreography.** The comments of `KEYS` and `place()` of `story.js` give the track, the stage, the window, and the caption.
- **Without JavaScript or with reduced motion.** `story-motion.html` sets the class `moving` or `still` before the first paint. On the landing page, it also sets `staged` if the motion is on, so that the first paint has the stage. Without `staged`, the page shows one window of the library and the steps as a contents page of two columns.
- **Listen.** A browser plays sound only after a press of the user, not after a scroll. The comment of the Listen button of `site/templates/landing.html` gives the voice, its files, and the marks of the words.
- **The 3D library.** The landing page and the features page show one view of a book room of the 3D library. The comment of the component `library_still` of `site/templates/live.html` gives the view, its files, and the way to render them.
- **Reads before writes.** The comments of `apply()` and `dims()` of `story.js` and of `flow` of `live.js` give the rule.
- **Write only a change.** The comments of `ReadwynLive.put` (`live.js`), of the `@property` rules of `story.css`, and of `layout()` and `apply()` of `story.js` give the rule.
- **Touch.** The comments of `glide` and of the resize listener of `story.js` give the rule.
- **Paging.** One gesture moves the story to the next or the previous stop, and the page then runs there by itself. The comments of the paging in `story.js` give the stops, the gestures of a finger, a wheel, a trackpad, and the keys, the run, and the settle after a scroll that the paging did not make. Check the paging with `Input.dispatchTouchEvent`, `mouseWheel` events, and key events in headless Chrome. Each gesture must end on the next stop, and a tap must not move the page.
- **The stops.** The comments of `STOPS`, `CI`, `layout()`, and `capMax` of `story.js` give the rule.
- **The pace of a run.** The comments of `CLOCK`, `prog`, `runTo`, and `frame` of `story.js` give the rule. Measure the pace in headless Chrome: read the values of the window (`--f` of `.flow-files`, the width of `[data-bar]`) in each frame of a run.
- **The checks.** The head comment of `story.js` gives the checks of a change of the motion: every stop for a cut, the first paint, the cost, and the look. The comments of `.flow-dev` and of `.staged:not(.placed)` (`story.css`) give the place of the e-reader of Sync and the first paint. The text of the e-reader has `flex: none`: a flex item with `overflow: hidden` shrinks to nothing.
- **A layer while it moves.** The comments of `place()` of `story.js` and of the classes `wm`, `shm`, `fm`, and `dkm` and of `.flow-glow` of `story.css` give the rule.
- **No motion that nobody sees.** The comments of `settled` (`story.js`, `story.css`), of the ring of the Listen button, of the wave of the player, and of `.nb-panel.off` and `.plr-at` (`story.css`) give the rule.
- **Listen on a phone.** The comments of `say` (`live.js`), of the voice in `apply()` and of Listen in `story.js`, and of `--xn` in `site/templates/flow.html` give the rule.

## Known traps of Zola

- **Tera 2**, **Components see no context**, **Braces in a component argument**, and **Component arguments:** the head comment of `site/templates/components.html` gives these traps.
- **A file with an extension** and **Feeds of a section:** the comment of `site/templates/latest.json` gives these traps.
- **Files outside `site/`:** `load_data` refuses a path outside `site/`, also through a symbolic link.
- **Missing filters:** Tera 2 has no `filter`, `map`, `concat`, or `trim_matches`, and `+` adds numbers only, not lists. Loop with an `if` instead, and count with a number.
- **`set` in a loop** (the comment of the tag counter of `site/templates/blog.html`), **`default` and `null`** (the comment of `dateModified` of `site/templates/ld.html`), and **`load_data` in `zola serve`** (the comment of the styles of `site/templates/base.html`).
- **Out of the sitemap:** `hidden = true` in the front matter of a page keeps it out of `sitemap.xml` and of the pages of its section. The page still builds.
- **`get_url` of a folder:** `get_url(path="download/")` drops the trailing slash. Write `config.base_url ~ "/download/"` for the address of a page.
- **Minified attributes:** `minify_html` removes the quotes of attribute values (`<script type=application/ld+json>`). A check that reads the built pages must parse the HTML, not search for quoted strings. The comment of the parser of `tools/site-tools/src/seo.rs` gives the same rule.

## Known traps of the Core Web Vitals

- **One Lighthouse run is no measure:** the module doc of `tools/site-tools/src/vitals.rs` gives the runs (`RUNS`) and the kept run.
- **`aspect-ratio: auto`:** it removes the ratio that `width` and `height` give an image. The image is 0 px high until it loads, and the page below it moves (a CLS of 0.05 on the landing page).
- **An element that rises from opacity 0 is not an LCP:** Chrome does not count an element that first paints at opacity 0. The headline of the landing page rises from opacity 0 (`.rise`), so the LCP is the largest element that paints at once.
- **A font at the highest priority blocks the simulated first paint:** Lighthouse counts each request at the priority "VeryHigh" as render-blocking. A browser gives that priority to each web font that the CSS uses ("Font preloads at a low priority").
- **A high priority can slow the LCP:** an image at `fetchpriority="high"` shares the bandwidth with the fonts of a headline. On a phone, where the headline is the LCP, the title image made the LCP 0.75 s slower.
