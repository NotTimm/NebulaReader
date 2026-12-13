# Privacy policy for Nebula Reader

Last updated: 13 December 2026

This policy covers the Nebula Reader app (`NotTimm.NebulaReader` on winget,
`io.github.NotTimm.NebulaReader` elsewhere) on Windows, Linux and macOS. It
is written for the current version; older versions have fewer of the
features below, and handle the ones they have in the same way.

## The short version

- Nebula Reader has no account, no ads, no analytics, no tracking and no
  crash reporting. Its developer runs no server for it and receives nothing
  from it.
- Your library, reading history, settings and sign-ins are stored on your
  own computer.
- The app goes online to look up series details, to check for updates, and
  to reach the servers and websites you choose to use. Each of these is
  listed below, with how to turn it off.

## What is stored on your computer

| What | Why |
| --- | --- |
| Library: the folders you added, file paths, titles, series details and covers | To show your library |
| Reading history: the page or place you're at, what's read or unread, when you last read it | To continue where you left off |
| Settings, including the Fandom wikis you follow and the books whose web links you always allow | To keep your preferences |
| Jellyfin sign-ins: server address, server and user name and ID, an access token, and a random device ID for this install | To stay signed in |
| OPDS catalogs: address, the user name and password if the catalog needs them, and the books and folders you picked | To stay signed in (OPDS has no tokens, so the password has to be kept) |
| ComicVine API key, if you add one | To look up Western comics |
| Downloads: comics and books you download | To read offline |
| Cache: covers, pages, server files, catalog links, wiki pictures | To open things faster |

They are kept in these folders:

| | Library, history, ComicVine key, downloads | Settings and sign-ins | Cache |
| --- | --- | --- | --- |
| Windows | `%APPDATA%\NebulaReader` | the same folder | `%LOCALAPPDATA%\NebulaReader\Cache` |
| Linux | `~/.local/share/nebula-reader` | `~/.config/nebula-reader` | `~/.cache/nebula-reader` |
| macOS | `~/Library/Application Support/NebulaReader` | the same folder | `~/Library/Caches/NebulaReader` |

If you choose another downloads folder, downloads go in a `Nebula Reader`
folder there. The Flatpak keeps its folders under
`~/.var/app/io.github.NotTimm.NebulaReader`. Beta versions on Windows and
macOS use their own copy of all of this, sign-ins included, in folders named
`NebulaReader Beta`.

## What is sent, to whom, and how to turn it off

Any server the app contacts sees your IP address and ordinary request
details, as with a web browser. Many requests also name the app and its
version. Beyond that:

| Service | When | What is sent | How to control it |
| --- | --- | --- | --- |
| [AniList](https://anilist.co) | On by default, for comics and manga (not books) in your library, including those from Jellyfin and OPDS | The series name, worked out from your folder, file or server titles, or the words you type to search again | Settings → Look up series online |
| [ComicVine](https://comicvine.gamespot.com) | Only if you add an API key | The series name, the series matched, and your API key | Remove the key, or turn off the same setting |
| [GitHub](https://github.com) | On by default: a check for a new version when the app starts, except in packages updated by a Linux distribution. An update is downloaded only when you ask for it | Nothing about you or your library | Settings → Check for updates on start |
| Your Jellyfin server | Only if you sign in | Your sign-in, this computer's name, the device ID and the app's version; what you open and download; reading progress, read and unread marks, and what you're reading now (which the server's administrator can see) | Sign out in Settings |
| OPDS catalogs | Only if you add one | Your user name and password if it has them, what you search for, and what you browse, open and download. Reading progress is not sent | Remove the catalog in Settings |
| [Wikipedia](https://www.wikipedia.org) and Wikimedia | Off by default | What you search for, and the pages and pictures you open | Settings → Library menu |
| [Fandom](https://www.fandom.com) and other wikis you add | Off by default | What you search for, and the pages and pictures you open | Settings → Library menu |

Links you open in your browser, from a book or from the app, are handled by
your browser and the website.

These services are independent of Nebula Reader, and what they do with a
request is covered by their own policies:
[AniList](https://anilist.co/terms),
[GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement),
[Wikimedia](https://foundation.wikimedia.org/wiki/Policy:Privacy_policy),
[Fandom](https://www.fandom.com/privacy-policy), and for ComicVine the
policy linked from its website. A Jellyfin server or OPDS catalog is run by
you or by whoever gave you access to it. The developer shares no data with
them or with anyone else, and sells none, because the developer has none.

## How sign-ins are protected

- With Jellyfin's Quick Connect, the app never sees your password. If you
  sign in with a password instead, it is sent once to your server and not
  saved. Only the access token is kept.
- An OPDS password is sent only to the catalog's own address, never to other
  sites a catalog links to.
- Tokens, OPDS passwords and the ComicVine key are stored in plain files,
  **not encrypted by the app**. On Linux and macOS those files can be read
  only by your user account; on Windows they are in your user profile and
  have its permissions. Anyone who can use your account, or other programs
  running as you, could read them.
- Connections to AniList, ComicVine, GitHub, Wikipedia and Fandom are
  encrypted (HTTPS). Connections to a Jellyfin server or OPDS catalog are
  encrypted only if its address uses `https://`. If you type an address
  without `https://`, the app tries HTTPS first and may then use plain HTTP,
  which others on the network could read. Type `https://` to rule that out.

## Keeping and deleting data

Everything stays on your computer until you delete it. The caches of
extracted pages, server files and wiki pictures are trimmed when the app
starts, once they go over a size limit.

- **Jellyfin:** signing out deletes the token from your computer, asks the
  server to end it, and removes that server's library, history and downloads
  from the app. You can also revoke the app under Devices in Jellyfin.
  Progress already saved on the server stays there.
- **OPDS:** removing a catalog deletes its user name and password, library
  entries, history and downloads from the app.
- **ComicVine:** saving an empty key in Settings deletes it.
- **Downloads:** remove one, or all, on the Downloads page.
- **Everything:** close the app and delete the folders listed above.
  Uninstalling does not delete them, so that reinstalling keeps your
  library. Your own comic and book files are not in those folders.

Cached covers and files can stay after you sign out or remove a catalog;
deleting the cache folder clears them, and is always safe. Reading progress
that hadn't reached a Jellyfin server yet can also stay in the library
database. Downloads on a drive that isn't connected at the time are not
deleted from it. The
developer holds no data about you, so there is nothing to request or delete
there.

## Your choices

The optional connections (Jellyfin, OPDS, ComicVine, Wikipedia, Fandom) are
made only after you set them up or turn them on. The two that are on by
default, the series lookup and the update check, can be turned off in
Settings at any time, and the app works fully offline with your own files.

## Changes and contact

Changes to this policy are made in this file, and its
[history](https://github.com/NotTimm/NebulaReader/commits/master/PRIVACY.md)
shows every one. The app is open source, so you can check all of this in
[the code](https://github.com/NotTimm/NebulaReader).

Questions: open an
[issue](https://github.com/NotTimm/NebulaReader/issues). Issues are public,
so please leave out passwords, tokens and anything else private.
