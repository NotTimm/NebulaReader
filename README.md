<p align="center">
  <img src="res/icons/hicolor/256x256/apps/io.github.NotTimm.NebulaReader.png" width="128" alt="Nebula Reader icon">
</p>

<h1 align="center">Nebula Reader</h1>

<p align="center">
  <b>Comics, manga and books in one library.</b><br>
  Made for the COSMIC desktop, at home on KDE Plasma, GNOME, Windows and macOS.<br>
  Frosted glass on COSMIC, Mica and Acrylic on Windows 11.
</p>

<p align="center">
  <a href="https://github.com/NotTimm/NebulaReader/releases/latest"><img src="https://img.shields.io/github/v/release/NotTimm/NebulaReader?label=download&color=e8857f" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/NotTimm/NebulaReader?color=7a7fd6" alt="GPL-3.0 license"></a>
  <img src="https://img.shields.io/badge/platforms-Linux%20%C2%B7%20Windows%20%C2%B7%20macOS-555" alt="Linux, Windows and macOS">
  <a href="CONTRIBUTING.md"><img src="https://img.shields.io/badge/PRs-welcome-5aa469" alt="Pull requests welcome"></a>
</p>

<p align="center">
  <img src="res/screenshots/library.png" width="820" alt="The library in a frosted glass window on COSMIC: a Continue Reading shelf of comics, manga and books, and a comics library from a Jellyfin server">
</p>

Point Nebula at the folders your collection already lives in, sign in
to your Jellyfin server, or add an OPDS server like Komga or Kavita, and
it builds a library of series with covers, progress and a **Continue
Reading** shelf. Messy file names are cleaned up and matched online for
proper titles and descriptions. Browse public collections like Project
Gutenberg, and then Nebula gets out of the way so you can read. (Optional
native views for Wikipedia and Fandom wikis are built in too, off by default.)

> Nebula Reader was called **Cosmic Comic** up to 0.1.0-beta.4. Upgrading
> keeps your library, progress and settings: the first start moves them over.

## Download

Grab a package from the
[latest release](https://github.com/NotTimm/NebulaReader/releases/latest):

| Your system | Download | Install |
|-------------|----------|---------|
| **Fedora** | `nebula-reader-<version>-1.fc<NN>.x86_64.rpm` | `sudo dnf install ./nebula-reader-*.x86_64.rpm` (or via COPR `timbo-slice/nebula-reader`) |
| **Ubuntu, Pop!_OS, Debian** (24.04+) | `nebula-reader_<version>_amd64.deb` | `sudo apt install ./nebula-reader_*_amd64.deb` |
| **Any Linux, Flatpak** | `NebulaReader-<version>-x86_64.flatpak` | `flatpak install --user ./NebulaReader-*.flatpak` |
| **Any Linux, AppImage** | `NebulaReader-<version>-x86_64.AppImage` | `chmod +x NebulaReader-*.AppImage`, then run it |
| **Windows 10/11** | `NebulaReader-<version>-windows-x64-setup.exe` | Run it. It installs for your user, no admin needed |
| **Windows, portable** | `NebulaReader-<version>-windows-x64.zip` | Unzip anywhere, run `nebula-reader.exe` |
| **macOS** (Apple Silicon) | `NebulaReader-<version>-macos-arm64.dmg` | Open it, drag Nebula Reader into Applications |

Coming soon: `winget install NotTimm.NebulaReader`, Homebrew Cask, and Flathub
(which is also how apps reach the COSMIC Store).

<details>
<summary>Notes on installing, upgrading and unsigned builds</summary>

- Use `dnf`/`apt` as above rather than `rpm -i`/`dpkg -i`, so the
  libraries it needs (`libarchive`, `libxkbcommon`, `openssl`, ...) come
  along. The `.rpm` and `.deb` also replace an old `cosmic-comic` package.
- **Updates:** Nebula tells you when a new version is out (Settings →
  About has a switch for the check). From 0.1.7 on, on Windows (installer
  or zip) and on the Mac, **Update now** downloads it, checks it's signed
  by the Nebula release key, and restarts into the new version. On the
  Mac that needs the app in Applications, not opened from the disk image.
  **Beta versions** (Settings → About, on those same installs) has
  Nebula follow the betas too; a beta keeps its own copy of your library
  and settings, and turning it off offers to switch back.
  Other installs update the usual way for them (see below). The
  `.app.tar.gz` on each release is what the Mac app downloads to update
  itself; you don't need it. Every release file also has a `.minisig`
  signature you can check yourself with
  `minisign -Vm <file> -P RWQxSx3YOrrlrxqPlxFEY6QXstC2sjcXdOCKJNHI1xtIKT1o8nN41ZIV`.
- To upgrade a Linux package, install the newer one the same way. To remove,
  `sudo dnf remove nebula-reader` or `sudo apt remove nebula-reader`. Your
  library and settings are kept either way.
- Windows SmartScreen may warn about an unrecognised app because the
  installer isn't code-signed: **More info → Run anyway**.
- The Mac app isn't notarized, so the first launch is blocked. Open it
  once, then **System Settings → Privacy & Security → Open Anyway** (on
  macOS 14 and older, right-click the app and choose **Open**). Or run
  `xattr -dr com.apple.quarantine "/Applications/Nebula Reader.app"`.
- Beta versions such as `0.1.0-beta.1` are packaged as `0.1.0~beta.1`, so
  they sort before the final release and upgrade cleanly.
- Another distro? Build from source with `./install.sh` (below).

</details>

## Highlights

### 📚 One library for everything

- Add the folders you already have. Series folders, loose issues, chapter
  folders of images and manga downloader layouts
  (`Title/English/Ch N ….cbz`) are all recognised and grouped into series.
- Names are tidied offline (`Civil War 001-007 (2006-2007) GetComics.INFO`
  becomes `Civil War`), then matched with **AniList** for manga and
  **ComicVine** for Western comics: canonical titles, descriptions,
  publishers, issue titles and cover dates. Wrong match? Search again with
  your own words.
- Who made it and when: series show their writers and artists and the
  years they ran, issues their release dates, books their author. These
  come from the files themselves (`ComicInfo.xml`, EPUB), Jellyfin,
  AniList and ComicVine.
- Read, unread or "page 12 of 30" for every issue, a Continue Reading
  shelf, and search across the library.
- Every series and one-shot has its own page with the cover, description
  and details; Continue Reading jumps straight back in. Right-click a
  cover to read, download, mark it read, show it in its folder or see its
  **Properties** (format, location, pages, page size, size on disk).
- CBR comics from Jellyfin stream page by page. The first time one is
  opened, Nebula creates an index of its pages ("Creating index of CBR
  comic…") and keeps it, so later opens start right away. Right-click a
  series to build the indexes ahead of time.
- Drag a file or folder onto the window to open it.
- Libraries on a USB drive are kept while the drive is unplugged and come
  back when it's plugged in again.

<p align="center">
  <img src="res/screenshots/series.png" width="820" alt="The Fire Punch series page: cover, years, creator, AniList genres and description, and the chapter list with download and mark-read buttons">
</p>

### 📖 Books that read like a book

<p align="center">
  <img src="res/screenshots/book.png" width="820" alt="Midnight in Chernobyl open on its first chapter as two facing pages of frosted glass, with the time left in the chapter below">
</p>

- EPUBs turn pages like an e-reader: **one page, or two side by side**
  like an open book, or scroll if you prefer. Lines are never cut in half
  at the bottom of a page.
- Print-style typography: justified text, first-line indents, chapter
  openings set lower on the page.
- Pick the typeface, size, line spacing, line width and theme (Paper,
  Sepia, Dark, Night, or follow the desktop).
- Maps and photos fit the page; click one to open it full-window and zoom.
- The book's own table of contents, time left in the chapter and how far
  through the book you are. The top bar says which chapter you're in
  ("Chapter 3 of 27", or "Preface" before the first), counting only real
  chapters.
- Books that put several chapters in one file (Project Gutenberg's do)
  are split into their real chapters: Moby Dick has its 143.
- Links work: the book's own contents and "see chapter 5" open that
  chapter, and web links ask before opening your browser.
- A touchpad swipe turns one page.

<p align="center">
  <img src="res/screenshots/book-settings.png" width="640" alt="The Reading panel open beside a book: text size, typeface, line spacing, justify, layout, line width and theme">
</p>

### 🖼️ Comics and manga, your way

<p align="center">
  <img src="res/screenshots/reader.png" width="820" alt="A two-page spread of an Avengers comic, streamed from a Jellyfin server, with the server name and its online dot in the title bar">
</p>

- CBZ, CBR, CB7, CBT and folders of images, with embedded `ComicInfo.xml`.
- Single or two pages at a time (a two-page spread shows on its own),
  **right-to-left (manga) mode** (`R`, flipping arrow navigation and
  two-page spread order), theater mode (a black backdrop, on by default),
  and Fit Page, which sizes the window to the page.
- Full screen hides everything but the page, with the time and battery
  in a corner like an e-reader; move the pointer to the top to bring the
  header bar back.
- Zoom with the mouse wheel (hold Shift for finer steps), Ctrl + scroll
  on a trackpad, or a pinch (Windows touchpads included), and pan by
  dragging. With a mouse, hold
  Ctrl (Cmd on a Mac) and scroll to move down a zoomed page (add Shift
  to move sideways). On a touchscreen,
  pinch to zoom and drag with one finger to move around; a flick glides
  on. The zoom stays as you
  turn pages, and each new page starts at its top; a two-page spread
  shows whole, and your zoom comes back on the page after it.
- Fit to Width (`Space`, or its button in the header bar) makes a comic
  page as wide as the window, from its top, with a quick snap; scroll
  down to read the rest (or hold `↓` / `↑`, so the keyboard alone will
  do). It stays on as you turn pages, each starting at its top, and
  `Space` again shows the whole page.
- CBRs open right away: the pages are listed from the archive's headers,
  and it's unpacked in the background as you reach it, then cached, so
  page turns stay instant.
- A chapter list (C) with the whole series, grouped by volume when the
  file names say so (or in blocks of 25), with a dropdown to jump between
  them.
- An info panel with the issue's `ComicInfo.xml` and what was matched
  online.

<p align="center">
  <img src="res/screenshots/reader-zoom.png" width="640" alt="A comic page zoomed in on two panels">
</p>

### 🪼 Jellyfin built in

Sign in to your Jellyfin server with **Quick Connect** (no password
typing) and its book libraries sit right next to your local folders, with
an **All / Local / Jellyfin** switch at the top. Comic pages stream as you
read instead of downloading whole chapters, and progress syncs both ways
with Jellyfin's own web reader. The title bar shows which server a comic
comes from and whether it's online, and what you're reading shows on the
server's dashboard. **Download** whole series or single chapters to read
when the server can't be reached. [How it works](#jellyfin)

### 📡 OPDS catalogs

<p align="center">
  <img src="res/screenshots/catalog.png" width="820" alt="Dracula in Project Gutenberg's catalog: cover, author, two editions to download, a description and the book's details">
</p>

Add an OPDS catalog two ways:

- **As a library**, for a server of your own (Komga, Kavita, calibre-web,
  Stump and many more have one): pick the folders you want and they're
  synced into your library just like a Jellyfin library, with streaming,
  downloads and offline reading.
- **As a catalog**, for big public collections like **Project
  Gutenberg**: browse and search it, open a book's page (cover,
  description, editions), and download what you want to read. It gets a
  shelf in the library with its search and sections.

Tried with Project Gutenberg's catalog and Komga's demo server, not yet
with Kavita or others: please
[report](https://github.com/NotTimm/NebulaReader/issues/new/choose) how
it goes with yours. [How it works](#opds-catalogs)

### 🌐 Optional extras: Wikipedia & Fandom wikis

<p align="center">
  <img src="res/screenshots/wikipedia.png" width="820" alt="Wikipedia's main page in Nebula: today's featured article and the news, with a search box and a language menu"><br>
  <sub>Text from <a href="https://en.wikipedia.org/wiki/Main_Page">Wikipedia</a>, <a href="https://creativecommons.org/licenses/by-sa/4.0/">CC BY-SA 4.0</a>. <a href="https://commons.wikimedia.org/wiki/File:Javokhir_Sindarov_at_the_Naroditsky_Memorial_Rapid_and_Blitz_2026.jpg">Photo</a> by ChessKelly, <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>.</sub>
</p>

Turn them on in **Settings → Library menu** to read **Wikipedia** (30
languages, live daily main page) and any **Fandom** / MediaWiki wikis you
follow in the same native window — drawn by Nebula with infoboxes, tabs,
galleries, selectable text, smooth scrolling and a full-window picture
viewer. Both stay off until you enable them, and you can reorder or hide
any section in the library menu. [Wikipedia](#wikipedia-optional) ·
[Fandom](#fandom-wikis-optional)

### 🎨 At home on your desktop

<p align="center">
  <img src="res/screenshots/settings.png" width="440" alt="The Settings drawer: style, colors and theme import, background, theater mode, two-page spread and metadata lookup">
</p>

Nebula takes on the look of the desktop it runs on, including your
accent colour, light or dark mode and button shapes, and follows along
when you change them:

| Desktop | Style | Colours from | Title bar |
|---------|-------|--------------|-----------|
| COSMIC | COSMIC | the live COSMIC theme | libcosmic's header bar |
| KDE Plasma | Breeze | your colour scheme (`kdeglobals`), accent included | KWin's |
| Windows 10/11 | Windows 11 (Fluent) | light/dark mode and the accent shades Windows' own apps use | Windows' |
| GNOME, Budgie, ... | Adwaita | light/dark and accent (settings portal) | libcosmic's header bar |
| macOS | Adwaita shapes | light/dark mode and accent colour | macOS's |

Prefer another look? **Settings → Appearance → Style** picks the shapes
and the title bar (the title bar changes the next time Nebula starts);
light/dark mode and the accent colour still come from your system unless
you pick a colour theme below. **Buttons** makes any style round, slightly
round or square (COSMIC takes that from COSMIC Settings).

#### Frosted glass, on COSMIC and Windows 11

Your desktop shows softly through the whole app, book pages included, as
in the pictures above (taken on COSMIC):

- **COSMIC:** turn on frosted windows in COSMIC Settings and Nebula follows.
- **Windows 11** (22H2 or later, with Transparency effects on): pick the
  window's material in **Settings → Appearance → Window background**.
  **Mica**, the default, lets your wallpaper's colours glow through, like
  Windows' own Settings app. **Acrylic** is real frosted glass over whatever
  is behind the window. **Solid** turns it off. A change applies the next
  time Nebula starts.

<p align="center">
  <img src="res/screenshots/windows.png" width="820" alt="Wikipedia's main page in Nebula on Windows 11, the desktop's colours glowing softly through the window around the featured article and the news"><br>
  <sub>Text from <a href="https://en.wikipedia.org/wiki/Main_Page">Wikipedia</a>, <a href="https://creativecommons.org/licenses/by-sa/4.0/">CC BY-SA 4.0</a>. Photos from the articles <a href="https://en.wikipedia.org/wiki/Brian_Eaton">Brian Eaton</a> and <a href="https://en.wikipedia.org/wiki/Raoni_Metuktire">Raoni Metuktire</a>, under the licences given there.</sub>
</p>

Books have their own **Frosted glass** switch in the Reading panel (`A`),
and comics show it around the page with theater mode off (`T`).

#### Themes

**Settings → Appearance → Colors** switches from your system's colours to
a theme. Built in: COSMIC Dark and Light; Catppuccin Latte, Frappé,
Macchiato and Mocha; Coffee and Coffee Cream (warm browns); Dracula;
Everforest Dark; Gruvbox Dark and Light; Kanagawa; Nord; One Dark; Rosé
Pine and Rosé Pine Dawn; Solarized Dark and Light; and Tokyo Night. The
list scrolls when there are more than fit.

Bring your own in a format you may already have:

- **COSMIC themes** (`.ron`): export one from COSMIC Settings
  (Appearance → Export) or download one from
  [cosmic-themes.org](https://cosmic-themes.org).
- **KDE colour schemes** (`.colors`): from System Settings → Colors or the
  KDE Store.

Use **Import Theme…**, or drop files into the themes folder (**Open Themes
Folder**). The built-in themes are COSMIC `.ron` files in
[`res/themes/`](res/themes), handy to copy and edit. A theme changes
colours only; the Style setting still picks shapes and the title bar.

#### Languages

Nebula speaks **English** and **Spanish**, following your system's
language. **Settings → Appearance → Language** picks another one, and the
whole window switches straight away. More languages are a text file away:
see [how to translate Nebula](i18n/README.md).

## Keyboard and mouse

| | Comics | Books |
|---|---|---|
| Next / previous page | `→` `←` (flipped in RTL mode), `Page Down` `Page Up` | `→` `←` `Page Down` `Page Up` `Space` (`Shift Space` back), mouse wheel, or click the page edge |
| Fit to Width | `Space` (scroll down the page; `Space` again for the whole page) | |
| Scroll down / up | `↓` `↑` (held) while zoomed or fitted to width | `↓` `↑` a line |
| Contents / chapters | `C` | `C` |
| Full screen | `F` (`Esc` to leave) | `F` (`Esc` to leave) |
| Reading settings | `S` | `A`; text size `Ctrl +` / `Ctrl −`, `Ctrl 0` to reset (`Cmd` on a Mac) |
| Dual page / RTL / zoom / theater | `L` / `R` / `M` / `T`; `Ctrl 0` resets the zoom | |
| Info panel / copy the page | `I` / `P` | |
| Back | `Esc` leaves full screen, then Fit to Width, zoom or the chapter list, then goes back to the library | same |

Every reader button also has a hover hint with its shortcut.

On a series page, `Home` or the **Back to top** button jumps back up from
a long chapter list.

On Wikipedia and Fandom wikis: `↓` `↑` (held) scroll, `C` shows or hides an article's
contents, `Ctrl C` copies the selected text and `Ctrl A` selects the
page (`Cmd` on a Mac), `Esc` goes back, and in the picture viewer `←`
`→` step through the page's pictures.

## Jellyfin

Nebula reads the **book** libraries of a Jellyfin server (10.9 or newer;
tested with 12.2). Video libraries are ignored.

1. **Settings → Jellyfin**, type the server address (`192.168.1.20:8096`
   or `jellyfin.example.org`; https is tried first, then http) and press
   **Connect**.
2. A Quick Connect code appears. In Jellyfin, open your profile →
   **Quick Connect**, enter the code and approve it; Nebula signs in by
   itself (**Open Jellyfin** takes you straight there). If Quick Connect is
   turned off on the server, a password sign-in is offered instead. The
   password is sent once and never saved.
3. Each book library shows up as its own section, such as
   "Manga · myserver". Add as many servers and accounts as you like.
   **Sign out** ends the session on the server and forgets the token.

How it works:

- Only Jellyfin's access token is stored, in `jellyfin.json`, which only
  your user can read.
- CBZ and CBR chapters aren't downloaded whole; pages are fetched with
  HTTP range requests as you read, a few ahead. A CBZ (zip) has an index
  at its end, so one request finds every page. A CBR (RAR) has no index,
  so Nebula builds one: it hops from header to header with a small request
  per page, then saves the result so a chapter is only walked once.
  Right-click a series (or a chapter on its page) and choose **Build Page
  Indexes** to do that ahead of time, which also tells you which chapters
  are solid. Indexed chapters get a pages symbol on the series page, solid
  ones a box; hover it for what it means. What can't be read a page at a time (a "solid" CBR, other
  formats) is fetched whole into the cache, one chapter at a time as you
  reach it; above 100 MB Nebula asks first and shows the size (turn that
  off in **Settings → Jellyfin**). The cache trims itself to 2 GB.
- Progress uses the same fields as Jellyfin's web reader (the page in
  `PlaybackPositionTicks`, `Played` when a chapter is finished), so it
  carries over between machines and the Jellyfin web app. Marking chapters
  read or unread in Nebula updates Jellyfin too. Progress is saved once you
  stay on a page for a few seconds, not on every page turn.
- While a chapter is open, the server's dashboard lists it under active
  sessions, like a video playing in another Jellyfin app.
- Libraries re-sync on startup and from the refresh button next to the
  account in settings. The server's progress wins only when it's newer
  than this machine's.
- **Downloads:** a series page has **Download All**, each chapter a
  download button, a one-shot's page a **Download** button, and the
  reader's header bar downloads what's open. Downloads stay part of the Jellyfin
  library, marked with a badge, rather than becoming local files. When the
  server can't be reached, its libraries show only what's downloaded,
  Nebula retries every minute, and progress made meanwhile is sent once
  it's back (unless the server has something newer).
- The **Downloads** page (the download button at the top of the library
  once you have downloads, or **Settings → Jellyfin → Manage Downloads**) lists everything by
  series with its size, the total and the free space, and removes single
  chapters, series or everything. **Change Folder…** puts downloads
  somewhere else, such as a USB drive or SD card, and moves the existing
  ones there. Each file is written to the drive in full before it counts,
  so unplugging mid-download only loses that one file; downloads on a
  drive that isn't plugged in are kept and show as not connected. Eject
  the drive in your file manager before unplugging it.

No server handy? `tools/mock-jellyfin.py` serves a folder as a fake
Jellyfin books library (Quick Connect approves itself on the second poll;
password login is `tester` / `secret`):

```
python3 tools/mock-jellyfin.py ~/Comics/Manga --port 8097
```

## OPDS catalogs

> **New.** OPDS support is built from the OPDS 1.2 and 2.0 specs and the
> Page Streaming Extension and covered by unit tests. Adding a catalog
> such as Project Gutenberg, and a library on Komga (its demo server,
> over OPDS 2.0) have been tried for real; Kavita, calibre-web and other
> servers haven't yet.
> Reports, good or bad, are very welcome.

Nebula can add an OPDS catalog in one of two ways, and asks which when
you add it:

- **As a library**, for a server of your own (Komga, Kavita,
  calibre-web…): the folders you pick sync into your library like a
  Jellyfin library, and comics stream from the server.
- **As a catalog**, for big public collections like
  [Project Gutenberg](https://www.gutenberg.org/ebooks.opds/): you browse
  and search it, and download the books you want to read. Nothing else
  is kept: the catalog isn't crawled or copied, and only your downloads
  show in the library (under "Downloads · <catalog>").

To add one:

1. **Settings → OPDS**, type the catalog's address (for Komga that's
   `https://komga.example/opds/v1.2/catalog`, for Kavita the OPDS URL
   from your user settings, for Project Gutenberg
   `https://www.gutenberg.org/ebooks.opds/`) and, if it asks for one, a
   username and password. Press **Connect**, then pick **Add as a
   library** or **Add as a catalog**.
2. **As a library:** the **Catalog** page opens. Walk its folders, and
   press **Add to Library** on the ones you want (a library, "All
   series", "By series"…). Each folder of books becomes a series in your
   library; books listed straight in a folder you added are grouped by
   the series in their names. A folder with a thousand books or more, or
   the whole catalog, asks first. **Choose Folders** in settings comes
   back here.
3. **As a catalog:** browse its folders or search it. Open a book to see
   its cover, description and editions, and press **Download**. It joins
   your library; **Remove Download** takes it out again. The search
   button in the library's header (**Browse catalogs**) comes back here.

On any Catalog page, the sort and filter options a catalog offers
("Newest", "Title", "Language: French"…) show as buttons above the list.
Project Gutenberg has none in its feeds, but its search takes a language:
`dracula l.en` finds English editions only, and `l.fr` lists French books.

How it works:

- An OPDS catalog has no fixed layout and lists the same book in many
  places ("By author", "Newest"…), so only the folders you added are
  synced, a few folders below each at most. A book found twice stays in
  the first series it was found in.
- Comics stream page by page like Jellyfin's: a CBZ or CBR with HTTP
  range requests, or pages the server sends as images (OPDS Page
  Streaming, which Komga, Kavita and others offer, also for PDFs). What
  can't be streamed is fetched whole first. Downloads and offline reading
  work the same as for Jellyfin.
- OPDS has no way to save reading progress to the server, so progress
  stays on this computer. A server's own page-streaming position is read
  when it offers one.
- A username and password are kept in `opds.json` (owner-only) because
  OPDS has no tokens, and only ever sent to the catalog's own address,
  never to other sites a feed links to.
- Books only for sale or loan, or in a format Nebula can't read (Kindle,
  PDF downloads from a catalog), show as **Open in Browser**.

## Wikipedia (optional)

Turning on **Wikipedia** in **Settings → Library menu** adds it to
the library's source menu (top left). It opens Wikipedia's main page as the site shows it that day:
today's featured article, Did you know, In the news, On this day (with
its births and deaths), the featured list and picture, with their
pictures and links, plus the most-read articles. Search and Random
article are at the top. Articles are drawn by Nebula, not a web view,
and laid out like the site: one scrolling page with the contents in a
sidebar (closed until you open it), the infobox beside the lead,
pictures beside the text, tables whose rows and columns line up, and
links that open other articles. Other languages' main pages show the
day's feed instead.

- **30 languages:** the menu on the main page's top bar switches between
  Wikipedias (English by default, remembered).
- **Select and copy:** drag across as much of an article as you like
  (double-click a word, triple-click a paragraph, drag to the top or
  bottom edge to scroll). `Ctrl+C` copies, `Ctrl+A` selects all, and
  right-click has Copy and Select All.
- **Scrolling** glides like a browser's, and `Up`/`Down` held scroll the
  page. `C` shows or hides the contents. Your place is kept when you
  show the contents, open a picture, or go Back to a page.
- **Pictures:** click one to see it full window; `Left`/`Right` step
  through the page's pictures, `Esc` closes.

Articles come from Wikipedia's public API under
[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) and are
credited on every page, with a link to read them on Wikipedia. Nebula
isn't made by or connected to Wikipedia or the Wikimedia Foundation.
It's off unless you turn it on.

## Fandom wikis (optional)

Turning on **Fandom** in **Settings → Library menu** adds a Fandom page
to the menu, under Wikipedia (move it anywhere you like there). It
starts with **Your wikis**: type a wiki's name (`Resident Evil`), its
subdomain (`residentevil`) or its address
(`attackontitan.fandom.com/es` for another language) and press
**Follow**. Each wiki you follow is a card with its logo and colour;
click one to open its main page.

A wiki reads like Wikipedia does in Nebula: its main page, **search**
and **Random article** at the top, and articles drawn by Nebula on one
scrolling page with the contents beside them. Fandom's character
infoboxes (with their picture tabs), tabbed sections (Anime / Manga…),
galleries and rows of picture links all come through, headed in the
wiki's own colour. A link to another Fandom wiki opens it here, with a
**Follow** button if you don't follow it yet. Selecting and copying,
scrolling, `C` for the contents and the picture viewer work as on
Wikipedia, and Wikipedia and Fandom each keep their own place and Back
history.

Pages are fetched from each wiki's public API only when you open them,
and every page is credited to its wiki under the wiki's licence (most
Fandom wikis' text is CC BY-SA), with a **View on Fandom** button.
Other MediaWiki sites (wiki.gg, say) can be followed by their address
too. Nebula isn't made by or connected to Fandom. It's off unless you
turn it on.

## ComicVine metadata (optional)

AniList only knows manga, so Western comics (Marvel, DC and so on) are
matched on [ComicVine](https://comicvine.gamespot.com/api/), which needs
a free API key. Either set `COMICVINE_API_KEY` in your environment or
paste the key into **Settings → Metadata**.

## Where your data lives

Outside the install location, so it survives reinstalls and upgrades. On
Linux:

| Path | Contents |
|------|----------|
| `~/.local/share/nebula-reader/library.db` | Library, reading progress, metadata |
| `~/.config/nebula-reader/settings.json` | Preferences |
| `~/.config/nebula-reader/themes/` | Your imported themes |
| `~/.local/share/nebula-reader/downloads/` | Chapters and books downloaded from Jellyfin and OPDS for offline reading (or a `Nebula Reader` folder in the download folder you picked). Called `jellyfin-downloads` before 0.2.0; it's renamed on the first start. |
| `~/.config/nebula-reader/jellyfin.json` | Jellyfin servers and access tokens (owner-only file, no passwords) |
| `~/.config/nebula-reader/opds.json` | OPDS catalogs, their folders in the library, and usernames and passwords (owner-only file) |
| `~/.cache/nebula-reader/` | Cover thumbnails, unpacked CBRs and Jellyfin chapters fetched whole (each kept under 2 GB), CBR page indexes; safe to delete |

On Windows everything except the cache (library, settings, themes,
Jellyfin accounts and downloads) is in `%APPDATA%\NebulaReader\` and the
cache is `%LOCALAPPDATA%\NebulaReader\Cache\`. On macOS it's
`~/Library/Application Support/NebulaReader/` and the cache is
`~/Library/Caches/NebulaReader/`. The Flatpak keeps its own copies under
`~/.var/app/io.github.NotTimm.NebulaReader/`.

The database is migrated in place on startup, so upgrading never means
wiping your library.

Nebula has no accounts, ads or tracking. [PRIVACY.md](PRIVACY.md) lists what
it stores, what it sends to which service, and how to turn that off.

## Building from source

On Linux, with Rust and the development packages for `libarchive`,
`openssl` and `libxkbcommon` installed:

```
./install.sh
```

That builds Nebula and installs it to `~/.local` (binary, launcher entry
and icon) without sudo. Run it again any time to update: it pulls the
latest commit, rebuilds and reinstalls. Use
`NEBULA_PREFIX=/usr/local ./install.sh` for another prefix.

Windows builds, packaging, releases and the libcosmic fork are covered in
[docs/DEVELOPING.md](docs/DEVELOPING.md).

## Contributing

**Help is very welcome, and pull requests from anyone are too.** Nebula is
a one-person project so far, and there's plenty of room to shape it:

- 🐛 **Found a bug?** [Open an issue](https://github.com/NotTimm/NebulaReader/issues/new/choose),
  even a short one. Reports from Windows, macOS, KDE, GNOME and
  touchscreens are extra helpful, since those get the least testing.
- 💡 **Have an idea or a wish?** Suggest it in an
  [issue](https://github.com/NotTimm/NebulaReader/issues). Small
  touches and big features are both fair game.
- 🛠️ **Want to code?** Fork, change, and send a pull request; no need to
  ask first. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to build it,
  where things live, and lists ideas waiting for someone to pick them up.
- 🌍 **Translate it** into your language: one text file, no code needed
  ([how](i18n/README.md)). English and Spanish are there so far.
- 📦 **Package it** for your distro, or improve the docs.

Nebula is built with Rust and [libcosmic](https://github.com/pop-os/libcosmic).
If you like it, a ⭐ helps other people find it.

## License

[GPL-3.0](LICENSE).
