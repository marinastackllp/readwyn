# The answers for the App Privacy label

App Store Connect › the app › App Privacy. The App Store Connect API cannot set these answers: the owner enters them in the web form.

## Data collection

Question: "Do you or your third-party partners collect data from this app?"

Answer: **No, we do not collect data from this app.**

The reasons:

| Connection | What leaves the Mac | Why it is not collection |
|---|---|---|
| Open Library, Google Books | The ISBN, or the title and the first author, of a book whose details the user fetches | The user starts the request. The request goes to a public service, and Readwyn keeps nothing on a server. |
| Downloads of dictionaries, voices, artwork, and books (kaikki.org, huggingface.co, readwyn.com) | The request for the file | The request has no data of the user. |
| Another Mac of the user, a reader app (OPDS) | Books and library data, over TLS 1.3 or the home network | The data goes from the user to the user's own devices. No server of the developer is in the path. |
| Goodreads | Shelves, ratings, reviews, and progress, with the user's own Goodreads account | The user signs in and starts each sync. The data goes to the user's account. The developer receives nothing. |

Readwyn has no analytics, no crash reporting of its own, no advertising, and no account.

## Tracking

Answer: **No.** `NSPrivacyTracking` is `false` in `macos/PrivacyInfo.xcprivacy`.

## Privacy policy URL

https://readwyn.com/privacy/
