# Notes for Claude

The app is **Nebula Reader** ("Nebula" in launchers and the title bar),
app ID `io.github.NotTimm.NebulaReader`, binary `nebula-reader`, repo
`NotTimm/NebulaReader` (renamed from `nebula-reader` for Flathub's app ID
check; old URLs redirect). It was
Cosmic Comic up to 0.1.0-beta.4; data folders are moved over on first
start (`src/platform/mod.rs`). winget: `NotTimm.NebulaReader` (PR #457615; #457241 and #454452 were auto-closed as empty); the old `NotTimm.CosmicComic` PR #454352 was closed unmerged.

## Workflow

- Commit as the owner: `git config user.name "Tim Singel"` and
  `git config user.email "gamer.tdogtim@gmail.com"` before the first commit
  (cloud sessions default to a Claude identity); Claude goes in the
  `Co-Authored-By` trailer.
- Commit small, logical steps with descriptive messages and push often, so
  work can be picked up locally at any time.
- Push to `master` regularly, not just at the end: the owner follows
  progress from the repo page. Each commit that builds and passes
  `cargo test` goes to `master` right away (fast-forward or a merge commit;
  never squash, the history is the log). Keep the session branch in sync.
- Don't make releases (version bumps, tags, publish runs) unless the owner
  asks for one. Every release gets detailed, user-facing release notes in
  `packaging/release-notes/<version>.md` (the publish job uses them and
  fails without them); give the owner the same notes in the chat. Push features to `master`; a test build without `publish`
  is fine when useful.
- Claude sessions' GitHub tokens may lack the `workflow` scope, so changes
  under `.github/workflows/` can be refused on push or merge. When that
  happens, park the new file under `packaging/pending/`, push that, and ask
  the owner to paste it over the workflow on github.com.

## Project

- Rust + libcosmic (the owner's fork `NotTimm/libcosmic`, pinned by `rev` in
  `Cargo.toml`). Goal: stay in sync with `pop-os/libcosmic`. Run
  `tools/libcosmic-drift.sh` at the start of a session and before every
  release. **Syncing is a release blocker:** never bump, tag or publish
  while the drift script reports upstream commits missing; merge them
  first (merge, never rebase; steps in docs/DEVELOPING.md), tell the owner
  what's new, and check the fork's patches (listed above the libcosmic
  dependency in `Cargo.toml`) are all still there before pinning it. Runs on COSMIC, KDE, GNOME and Windows; per-OS code lives in
  `src/platform/`, per-desktop theming in `src/platform/look.rs`.
- Linux build deps: `libarchive`, `libxkbcommon`, `wayland`, `openssl` dev
  packages plus `pkg-config`. Windows: libarchive from vcpkg (see docs/DEVELOPING.md, which holds the
  build/packaging/release docs; README.md is the user-facing page).
- Packaging scripts are in `packaging/`; `.github/workflows/release.yml` builds
  the .deb, .rpm, AppImage, .flatpak, Windows .zip/setup and macOS .dmg, and a manual run with
  `publish` ticked creates the GitHub Release `v<Cargo.toml version>`.
- The owner's editor is Neovim; use `nvim`, not `nano`, in instructions.
  Their shell on Linux is fish (give `set -x VAR value`, not `VAR=value`).
- Jellyfin: `src/jellyfin.rs` (API client, accounts in `jellyfin.json`),
  `src/remote_zip.rs` (CBZ pages over HTTP ranges) and
  `src/app/jellyfin_view.rs` (sync, reader window, settings UI). Library keys
  are `jellyfin://<serverId>-<userId>/<itemId>`; never call
  `library::sync_issues` on them from the reader, since it deletes chapters
  that aren't loaded. Test against `tools/mock-jellyfin.py`.
- Jellyfin dashboard: while a server item is open the app reports a reading
  session (`/Sessions/Playing`, check-ins, `/Playing/Stopped`). Never send a
  position in these, and send the stop with `Failed: true`: books have no
  run time, so Jellyfin otherwise marks them read and clears the position
  (`UserDataManager.UpdatePlayState`). Progress goes through
  `save_progress` only. `jellyfin-reading.json` in the config dir marks an
  item left open; the next start ends that session and re-saves progress.
- Jellyfin downloads (`src/app/downloads.rs`): files in
  `data_dir()/downloads/<account>/<itemId>.<ext>` (was `jellyfin-downloads`
  until 2026-11-01; `library::rename_downloads_folder` moves it and the
  rows' paths at start; books must keep
  the item id as the file stem), rows in the `downloads` table, issues keep
  their `jellyfin://` keys. `load_issues` prefers the downloaded file. A
  server whose sync fails to connect goes in `jf.offline`: its series and
  chapters are filtered to downloads, retried every 60 s. Saves that can't
  reach the server go to `pending_progress` and are sent at the next sync
  unless the server's `LastPlayedDate` is newer.
  The folder can be changed (`settings.download_dir`; files go in its
  `Nebula Reader` subfolder) and may be removable: never create the chosen
  folder itself, write `.part` + sync + rename (`platform/disk.rs`), keep
  rows whose files are on a disconnected drive (`DlState::Unavailable`),
  and never prune or remove those until the drive is back. The Downloads
  page is `AppView::Downloads` (`view_downloads`).

## Flathub: hands off

Flathub's generative AI policy
(https://docs.flathub.org/docs/for-app-authors/requirements) forbids AI
tools from opening or automating submission PRs or writing their
descriptions, commit messages or replies; Flathub manifests must not
contain AI-generated or AI-assisted content (disclosure doesn't exempt
them); AI-generated app code must be disclosed and may be rejected. So
Claude must not prepare, open or reply on the Flathub submission, and the
manifest under `packaging/flathub/` can't be what gets submitted. The owner
decides whether and how to submit. Research and debugging help is fine.

## The owner's machines

- Home PC: Fedora COSMIC (gaming). Laptop: Fedora COSMIC, with the repo at
  `~/Projects/cosmic-comic` and the libcosmic fork at `~/Projects/libcosmic`
  (what `tools/libcosmic-drift.sh` expects), and now also a fresh Windows
  install. Work: Windows only (PowerShell, VS Code, Visual Studio), where
  the owner tests the winget/installer builds.
- On the laptop, don't build unless asked to test: CI builds the packages.
  When asked, build gently (`nice -n 19 cargo build -j 4`,
  `CARGO_BUILD_JOBS=4 nice -n 19 just rpm`) and warn before deleting
  target dirs. Installing dev tools system-wide with `dnf` is fine (the
  owner runs the sudo). Don't touch `~/Projects/flathub`.
- Cloud sessions can't push `.github/workflows/` (see Workflow). They can
  attach `NotTimm/libcosmic` (add it to the session) and clone it next to
  this checkout, where `tools/libcosmic-drift.sh` finds it.

## Where things stand

Keep this short and current; it is the handoff between sessions (cloud or
the owner's laptop). Last updated 2026-12-11.

- Released: 0.1.7 (2026-10-19): in-app updates (`src/updater.rs`) for the
  Windows installer, Windows zip and Mac app, and minisign signatures on
  every release file (`sign` job, secrets MINISIGN_KEY/MINISIGN_PASSWORD,
  key ID AFE5BA3AD81D4B31; see docs/DEVELOPING.md). 0.1.7 is the first
  version that can update itself; the first real in-app update will be
  0.1.7 -> 0.1.8, so check that one on Windows and a Mac. 0.1.6 had the
  square corners, click-beside-drawer close, update banners and the
  volume-grouped chapter list (`src/app/chapter_list.rs`, not yet seen in
  the running app).
- The library banner says when a new version is out (closing remembers it
  in `dismissed_update`) and, on the first start of a new version, that
  it updated (`last_version`; not on a fresh install).
- The installer uses `CloseApplications=force`: winit ignores Windows'
  shutdown message, so silent installs over a running copy cancelled.
- Not verified in the GUI: Jellyfin downloads/offline reading (0.1.5) are
  unit-tested only. Unfetched remote chapter covers show a placeholder.
- Released 0.1.8 (2026-10-19) with everything below. Library cards open
  the series/details page (one-shots get a page without the chapter list,
  with a Download button); Continue Reading opens the reader. Downloads
  page with a choosable folder (USB-safe, see Jellyfin downloads above).
  Right-click menu on library cards and a Properties drawer
  (`src/app/properties.rs`, `ContextPage::Properties`).
  CBRs: local ones list pages from headers and extract lazily per archive
  (`comic::rar_page`); Jellyfin ones stream via `src/remote_rar.rs`
  (header walk, index cached in `cache/jellyfin-index`), solid ones are
  fetched whole after asking above 100 MB (`jf.blocked`). Caches trimmed
  to 2 GB at startup. Convert to CBZ was removed in 0.1.15.
- Privacy policy: `PRIVACY.md` (2026-12-13), the manifest's `PrivacyUrl`
  (`https://github.com/NotTimm/NebulaReader/blob/master/PRIVACY.md`): never
  move it, and update it (with its date) whenever the app stores something
  new, contacts a new service or changes how sign-ins are kept.
- winget: microsoft/winget-pkgs#457615 (`NotTimm.NebulaReader` 0.1.11, opened
  2026-10-21). A moderator asked for a privacy policy on 2026-12-13 (policy
  1.5.1); `PrivacyUrl` was added to the en-US manifest for it. Two earlier PRs (#454452, #457241) had passed validation but
  were auto-closed as empty after the branch was pushed back to fcb0e6200
  (the commit that only deletes 0.1.1); GitHub won't reopen them. Never
  re-run that old reopen command block. Branch `NotTimm.NebulaReader-0.1.0`
  in `~/Projects/winget-pkgs` must stay at 5a8ab004b (or later). Once merged, re-run
  the release workflow's `winget` job from the newest release to file
  updates; until then that job fails, which is expected.
- Fedora/COPR: `packaging/fedora/nebula-reader.spec` (offline build from
  the release + vendor tarballs, `NEBULA_DISTRO` turns off the GitHub
  update check), CI-built cleanly. COPR project `timbo-slice/nebula-reader`
  (owner's account), SCM + make srpm; the release workflow's `copr` job
  starts it (secret COPR_CONFIG, expires every 180 days). 0.1.11 built on
  Fedora 43, 44, 45 and rawhide (build 11180031).
- awesome-jellyfin: listing PR jellyfin/awesome-jellyfin#707 is open.
- Flathub: owner's call only, see "Flathub: hands off". The manifest in
  `packaging/flathub/` tracks the latest release (v0.1.5).
- Released 0.1.11 (2026-10-20): packaging only, the first release with a
  vendor tarball, so the first COPR build.
- Released 0.1.10 (2026-10-20): theater mode on by default
  (`Settings::default`), switched on once for settings saved before
  0.1.10 (`init` in `src/app.rs`), plus one-finger touch panning.
- Released 0.1.9 (2026-10-20): the Windows touchpad fix and Build Page
  Indexes below, both untried on the owner's machines so far.
- Build Page Indexes (`src/app/rar_index.rs`): right-click a Jellyfin
  series card or a chapter row to walk its CBRs' headers ahead of time
  (same `remote_rar` index file the reader uses). `App::unindexed` is
  worked out in the background (after a sync, a run, or leaving the reader).
  Tested against the mock with hand-built RAR5 files; solid detection is
  covered by `remote_rar`'s tests only.
- Windows touchpad: winit reports it as fractional `Lines`, like a wheel;
  libcosmic patch 11 (`WheelSource`) pans on those instead of zooming.
  Unit-tested only: the owner is to try it on a Windows laptop.
- Touchscreen (patch 12, after 0.1.9): one-finger drag pans a zoomed page
  on both axes with a flick glide, two fingers pan while pinching, and a
  pinch that starts zoom mode works at once. Unit-tested with simulated
  fingers only (no touchscreen here); the owner is to try it.
- Fit to Width (patch 13, in 0.1.12): `Space` in the comic reader (not
  books) or its header button; `App::fit_width`, never saved. The viewer
  eases in/out (160 ms), the wheel scrolls instead of zooming, new pages
  start at the top. Seen working in Xvfb; untried on real machines.
- Unreleased since 0.2.3 (2026-12-11): the series page is one scrolling
  page (cover, details, then chapters) wrapped in `gestures` for touchpad
  momentum; semibold labels (`labelled`), More/Less (`excerpt`),
  `split_notes` (AniList's "(Source: …)"), `comicvine::tidy_summary`, and
  the match controls behind "Wrong match?". Not yet seen in the running
  app. `context_drawer()` must always return the drawer: libcosmic asks
  for it while it slides shut and draws nothing for a disabled one. The
  drawer over the page is opaque on purpose (upstream too): the compositor
  blurs only what's behind the window, not our own page under the drawer.
  The same momentum is on the library, Downloads, catalogs, chapter
  lists and comic pages (`Gestures::viewer(fitted)` around
  `image::Viewer`: touchpad swipes glide on fitted or zoomed pages, the
  wheel glides only when fitted and zooms otherwise). Not on books in
  scroll mode. iced matches widgets by place, so pages built alike shared
  scroll state, and the new page's scrollable even took the old one's id
  (`Tree::diff` → `set_id`), so `scroll_to` missed it: wrap such a page in
  `gestures::separate_page`. A series opens at the top (or where it was,
  leaving the reader: `series_offset`), the library where it was left
  (`library_offset`). Back to top (2026-12-13, `back_to_top`, also `Home`) floats
  over the series page past 400 px. `init` turns the nav bar off: since the 2026-12
  libcosmic an empty one takes 15 px on the left and narrows the drawer.
  The owner declined docking the settings drawer to frost it.
  Catalog book pages and downloaded catalog books use the same labels:
  `opds::Record::parse` splits Gutenberg's "Label: value" summaries (only
  when most paragraphs are labelled; others stay as they are), shown by
  `library_view::record_details`. `NEBULA_OPDS_BOOK=<feed.xml> cargo test
  real_book_record -- --nocapture` prints how a saved feed is read.
  All crates updated; Flatpak runtime 26.08, Windows runner 2025. Kept on
  purpose: ubuntu-24.04 (glibc the .deb/AppImage need) and macos-15
  (Homebrew's libarchive is built for the runner's macOS).
- Released 0.2.2 (2026-11-19), the regular release of the four 0.2.2
  betas (Fandom, Library menu, Fit to Width fixes, Direct3D 12, Mica/
  Acrylic) on libcosmic fork `7ccf847` (0 upstream commits missing).
  The metainfo dropped the beta entries. The owner is to try it from
  COPR on their Fedora laptop.
- Windows backdrop (2026-11-19, in 0.2.2-beta.4 and 0.2.2; **seen working by the owner** on Windows 11, who likes the look): Mica (default),
  Acrylic or Solid behind the window, Windows 11 22H2+ (build 22621)
  with Transparency effects on, Direct3D 12 only. Everything is
  `cfg(windows)`; COSMIC and other Linux desktops are untouched (owner:
  platform-dependent features stay platform-specific).
  `src/platform/backdrop.rs`: `start` (top of `main`, after
  `gpu_defaults`) sets `WGPU_DX12_PRESENTATION_SYSTEM=Visual`
  (DirectComposition, the only see-through D3D12 surface) and returns
  the window's `PlatformSpecific` (`system_backdrop`,
  `no_redirection_bitmap`), passed through fork patch 19's
  `Settings::windows_window`; `look::theme` then makes the window
  background `BACKGROUND_ALPHA` (0.3) of its colour with
  `cosmic_theme::Theme::with_background_alpha` (text and controls
  unchanged); `extend_frame` (on `WindowOpened`) extends the DWM frame
  over the client area. `platform::backdrop_active()` makes the book
  view count as frosted. Settings → Appearance → Window background
  (Windows only, `Settings::window_backdrop`, next start). Way out if
  the surface misbehaves: `WGPU_DX12_PRESENTATION_SYSTEM=Hwnd`.
  Patch 19 also makes iced prefer premultiplied alpha on Windows
  (DirectComposition refuses straight alpha). macOS vibrancy
  (`NSVisualEffectView`) is the owner's possible follow-up.
- Flatpak job (2026-11-19): it failed at random with "Invalid
  cross-device link" when flatpak-builder updated the runtimes the
  build image ships (Docker overlay lower layer, EXDEV on rename). The
  workflow's "Make the Flatpak installation writable in place" step
  (copies the installation into the container's own layer first) fixed
  it; first passed in the 0.2.2-beta.4 run. `packaging/pending/` can go.
- Beta 0.2.2-beta.3 (2026-11-19): the Fandom main page and card work
  below (Bleach, Attack on Titan), libcosmic synced (fork `3f47a33`,
  upstream through be7937d: Wayland theme-update fixes, icons follow
  icon theme changes; iced unchanged).
- Beta 0.2.2-beta.2 (2026-11-17): the Fit to Width fixes below and
  libcosmic synced (fork `80dae52`, upstream through 12ae9ef: zbus 6,
  iced 115018bf with a large-window crash fix, theme/cosmic-launch
  fixes; `widget::scrollable` is now the function). Published; the Mac
  job now runs on `macos-15` (GitHub retired the macos-14 image).
- Fit to Width (2026-11-17): it snapped back to the top a second after
  Space while scrolling. Cause: the fit note (gone after 1.1 s), the
  chapter list and banners changed the reader's widget tree, so iced
  gave the page a fresh `image::Viewer` State, which eased to the top.
  `view_reader` now always builds stack[backdrop, note-or-Space], a Row
  with the chapter list optional at the end, and a banners column: keep
  that shape (anything that moves the viewer in the tree resets it).
  Space, Space returns to the same place on the page: fork patch 18
  (`resume_at`, `on_fit_left`), `App::fit_resume` (page, -1..1), cleared
  wherever `current_page` is set. Seen working in Xvfb. Owner had worked
  on this in a local Claude session on 2026-11-16 that was never pushed.
- Beta 0.2.2-beta.1 (2026-11-03): Fandom, the Library menu settings and
  the Windows Direct3D 12 default, with libcosmic synced (fork `5a6362d`,
  upstream through daca62bb: a cosmic-launch GPU fix and a docs example).
  The owner is trying Fandom on real wikis with it.
- Released 0.2.1 (2026-11-02): the two OPDS fixes below. Connect follows a
  feed's `rel="start"` link to add the catalog from its start page
  (`Feed::start`, `opds::is_other_page_of`; Gutenberg's search address
  gave a sectionless "All Books" catalog), and the library's source menu
  lists OPDS whenever an OPDS account exists, its shelf showing even with
  nothing downloaded (`sources_present`, `shelf_only` in library_view.rs).
  Both seen working by the owner.
- Released 0.2.0 (2026-11-02), the regular release of everything in the
  betas below plus the real Wikipedia main page, tables, chapter labels,
  OPDS series links and the Windows touchpad fix. The owner chose to
  release before trying the Windows test build: still to check on
  Windows are the pinch fix and an unexplained flicker (where/when not
  known yet). The metainfo dropped the beta entries (appstream ranks
  0.2.0 below 0.2.0-beta.N).
- Beta 0.2.0-beta.4 (2026-11-02): Wikipedia polish (30 languages,
  selection and copy, smooth/arrow scrolling, kept scroll place, C for
  the contents), the FloatFlow fix and the Windows pinch hook. Owner
  calls Wikipedia polished and tested (on Linux); OPDS is where they want
  it for now (tried on Gutenberg only). The owner is testing the beta on
  their other laptop.
- Beta 0.2.0-beta.3 (2026-11-02): Wikipedia (opt-in), the OPDS
  catalog shelf in the library (Copilot, PR #13: `view_catalog_quick_sections`,
  `OpdsMsg::BrowseTo`, which opens under the catalog's start via
  `shelf_trail`), catalog descriptions on downloaded books
  (`library::apply_fallback_metadata`, source "opds") and "Title; Or,
  Subtitle" one-shots shown by their title (`apply_fallback_display_title`).
  PR #13 ran rustfmt over app.rs, library_view.rs and opds_view.rs (the
  project has no rustfmt.toml and isn't otherwise formatted that way).
- Beta 0.2.0-beta.2 (2026-11-02): catalog mode, facets, EPUB chapter
  splitting and links, touchpad swipes, beta versions toggle, downloads
  folder rename and Downloads page by source, twelve themes. The first
  beta that can follow betas; beta 1 users install it by hand once.
- Beta 0.2.0-beta.1 (2026-11-01): OPDS, translations, arrow scrolling
  and the second Dependabot batch, as a GitHub pre-release. Betas (any
  version with a hyphen) skip the `copr` and `winget` jobs, and the
  update check (`releases/latest`) never sees them, so nobody is offered
  one. The Fedora spec carries `0.2.0~beta.1` (`upstream_version`
  turns it back into the tag form for its sources). The metainfo
  entry is `type="development"`.
- Released 0.1.16 (2026-10-28): Continue Reading counts chapters with a
  page saved on the Jellyfin server (`SeriesEntry::issues_in_progress`);
  before, a series started elsewhere showed only once a chapter was
  finished or opened here. Still one card per series. Fedora spec links
  the system libzstd.
- Released 0.1.15 (2026-10-28; 0.1.14 was tagged but never published: its
  vendor job failed on libcosmic crates from two sources, fixed by the
  `[patch."https://github.com/pop-os/libcosmic"]` section in Cargo.toml,
  whose rev must follow the libcosmic pin): Convert to CBZ removed (it needed write
  access to home; the Flatpak has `home:ro`), with `convert.rs`, its view,
  the `trash` crate and `library::rename_issue_file`. Opening a Jellyfin CBR
  without an index says "Creating index of CBR comic…"
  (`App::creating_index`, `rar_index::needs_index`); the ahead-of-time job
  says "Creating index(es) of CBR comic(s)…". Also the Dependabot batch and
  libcosmic synced through upstream 95236a94 (fork `756cd0f`). The owner is
  writing their own Flathub manifest against this release.
- Released 0.1.13 (2026-10-23): Ctrl (Cmd on a Mac) + a mouse wheel scrolls a
  zoomed comic page, with Shift sideways (patch 14); a touchpad's
  Ctrl + scroll still zooms, and on a whole page it does nothing. Seen
  working in Xvfb (give the window focus first: there's no window manager).
- Released 0.1.12 (2026-10-21): Fit to Width, the audit below, and card
  menus that download/remove one item for one-shots ("Download Book")
  and Continue Reading cards ("Download Issue"/"Download Book" for the
  chapter shown, "Remove Download" for just it:
  `CardAction::DownloadIssue`/`RemoveIssueDownload`); other series cards
  keep Download All / Remove Downloads. First release whose GitHub text
  comes from `packaging/release-notes/<version>.md`. COPR build started;
  the winget job failed as expected (first PR not merged yet).
- Audit 2026-10-21 (in 0.1.12): one DB commit per
  sync/scan (`library::batch`, synchronous=NORMAL); a failed dark-mode
  read never means light (Mac `defaults`, Windows registry, portal);
  Jellyfin chapters open in parallel (`open_streamed`); decoded pixels
  move into the handle (cache holds `PageSize`), nearby pages are
  `allocate`d on the GPU, `page_gen` drops decodes/covers/ComicInfo from
  a previous comic; Mac `._`/`__MACOSX` skipped (`comic::is_mac_junk`),
  Windows `$RECYCLE.BIN`/hidden skipped in scans; Cmd shortcuts on Mac;
  Trash via NSFileManager on Mac; at most 8 CBZs open (`forget_zip`
  before deleting); Drop for App sends Jellyfin progress (Mac Cmd+Q).
  Not done yet: Finder "Open With" on Mac (no CFBundleDocumentTypes,
  no openURLs handling), downloads/db in Roaming AppData on Windows,
  theme polling every 5 s instead of change signals, library grid
  rebuilt on every message, Jellyfin library fetch one folder at a time,
  scans re-open known archives with no concurrency cap.
- Arrow scrolling (patch 16, 2026-10-31, unreleased): holding Up/Down
  scrolls a zoomed or fitted comic page (`KeyScroll` in the fork's
  viewer: 0.9 screenfuls/s, 450–1400 px/s, starts at 60%, 150 ms ramp,
  0.1 s glide). The speed is the owner's to tune by feel; untried in the
  running app.
- Beta versions (2026-11-01, unreleased; first in the next beta): the
  self-updating installs (Windows installer and zip, Mac app:
  `updates::can_follow_betas`) have Settings → About → Beta versions.
  One install, switching channels (owner's choice): the channel is the
  file `update-channel` ("beta"/"regular") in the *regular* config dir
  (`platform::regular_config_dir`), so both builds read it; a beta build
  with no file is on the beta channel. Beta on: `check` takes the newest
  of `/releases` (betas included). Off on a beta build: it offers the
  newest regular release though older (`Release::back_to_regular`,
  "Switch back"). With no `update-channel` file, an install that has run
  a beta (its beta data folder exists, `platform::beta_data_exists`)
  stays on the beta channel after updating to a regular version, so it
  keeps its beta library and gets the next beta; betas save "beta" at
  start (`updates::remember_beta_channel`). Data: `updates::beta_data()` (decided once at start:
  beta build or beta channel, on those installs only) puts everything in
  `nebula-reader-beta` / `NebulaReader Beta`, made on first use as a copy
  of the regular folders without `downloads` (or `jellyfin-downloads`)
  (`platform::prepare_beta_data`, then the copy's downloads table and
  catalogs' saved books are cleared); downloads in a picked folder go in
  "Nebula Reader Beta". Linux packages and dev builds are unaffected.
  0.2.0-beta.1 predates this (no toggle, checks only regular releases):
  the next beta has to be installed by hand once. Untried on Windows/Mac.
- Wikipedia (2026-11-02, unreleased, first go; opt-in `Settings::wikipedia`,
  off by default): `src/wikipedia.rs` (REST API: feed/featured, page/html
  Parsoid, rest.php search, random; a small HTML tree → `Article` of
  sections, `Block`s, infobox `Table` with cell colours; hidden classes
  dropped) and `src/app/wiki_view.rs` (`AppView::Wikipedia`: main page
  boxes, article as one scrolling page like the site, collapsible (closed
  by default, `wiki.toc_shown`)
  contents sidebar jumping via a widget `Operation` (`FindSection`),
  figures beside the following text, credit + CC BY-SA + View on
  Wikipedia). It's a source in the library's dropdown
  (`LibrarySource::Wikipedia`, never saved as the library's filter;
  picking it opens the page, the dropdown stays there as the way back;
  shown whenever Wikipedia is on), with an own globe icon
  (`res/icons/ui/wikipedia.svg`). Pictures: decoded off-thread at shown
  size, disk cache `cache/wikipedia` (400 MB), batched arrivals like
  NebulaPlayer; viewer with ←/→/Esc; `FloatFlow` lays out floats like
  CSS. Owner wants the site's look, no web view, no tools/main
  menu, scrolling only (no pages). Never ship the Wikipedia logo or
  wordmark (trademarks); User-Agent names the app. 30 languages
  (`wikipedia::LANGUAGES`, dropdown on the main page's bar,
  `Settings::wikipedia_language`, default "en"; switching clears the
  history; a wiki without the daily feed gets an empty main page). C
  toggles an article's contents; Up/Down held scroll the page
  (`KeyScroll` in wiki_view.rs, same feel as patch 16, driven by
  `window::frames`). Text can be selected across paragraphs (patch 17:
  `Rich::on_select`/`selection`; the app keeps `TextSel` over keys
  handed out in reading order as `view` lays texts out, `wiki.texts`):
  drag, double-click a word, triple-click a text, Ctrl+C copies, Ctrl+A
  and the page's right-click menu (`TextAction`: Copy, Select All), Linux
  primary selection on release. Dragging near or past the page's top or
  bottom edge scrolls it (`drag_scroll_speed`: 30 px band, faster further
  out, up to 3000 px/s); the texts re-hit-test every frame while dragging
  (patch 17's second commit), so the selection follows.
  Wheel and touchpad scrolling glide like a browser (`app/gestures.rs`,
  ported from NebulaPlayer's `input.rs`: wheel steps ease out over
  ~75 ms, touchpad swipes fling), wrapped around the whole wiki page.
  Its `throttle` passes the page's `Scrolled` reports every 400 px and
  once settled, into `wiki.offset`; history entries keep their offset
  (Back restores it via `wiki.restore` once the page loads), and closing
  the picture viewer or coming back from the library scrolls back to it.
  Toggling the contents re-wraps the article, so `ToggleToc` measures the
  sections first (`MeasureSections` → `Layout::anchor`: section + how far
  through it), toggles, measures again and scrolls to the same place.
  Main page (2026-11-02): English reads the real Main_Page (Parsoid HTML,
  `wikipedia::parse_main_page`: boxes `mp-tfa/dyk/itn/otd/tfl/tfp` in the
  site's order and columns, `noprint` footers and `mp-afi` dropped,
  `thumbinner` pictures with captions, `hlist` as "a · b" lines, layout
  tables unwrapped) via `wikipedia::home()`, plus the feed for Most read
  (shown last; not on the site). Other languages fall back to the feed
  page. `Home` is cached per UTC day. `NEBULA_WIKI_MAIN=page.html` prints
  a saved main page's parse.
  `NEBULA_WIKI_LIVE=1 cargo test live_api -- --nocapture` hits the API;
  `NEBULA_WIKI_TEST=page.html` parses a saved article.
- Fandom (2026-11-03, unreleased; owner's call that reading pages one at
  a time through the API is fine under Fandom's terms): `src/fandom.rs`
  (any MediaWiki site with an `api.php`: `find` turns a name, subdomain
  or address into `candidates`, reads siteinfo + rightsinfo and the
  theme colour from `wikia.php?controller=ThemeApi&method=themeVariables`
  (`--theme-accent-color`; unverified that this endpoint answers);
  `action=parse` pages, list=search + generator pageimages, list=random).
  Followed wikis are `Settings::fandom_wikis` (`fandom::Wiki`, id =
  server + script path). Parsing is `wikipedia::parse_article_on` with a
  thread-local `ParseSite` (article path, server, accent): the parser
  now also handles `mw-parser-output`, `/wiki/` and full-address links,
  red links, `data-src` lazy pictures, portable infoboxes
  (`portable_infobox` → `Table`, `Table::infobox`), galleries and rows of
  picture links (`Block::Gallery`, `GalleryItem::link`), and tabbers
  (`Block::Tabs`, wds / Tabber / TabberNeue; picked tab in
  `WikiState::tabs`). `full_size` knows `/revision/latest/…`. The page
  is `wiki_view.rs` with a `Site` (Wikipedia | Fandom(None = "Your
  wikis" list | Some(wiki))); history entries carry their site.
  Wikipedia and Fandom keep separate `WikiState`s: `App::wiki_parked`
  holds the one not shown (`wiki_enter` swaps; picture arrivals go to
  both). Links to other `*.fandom.com` wikis open in the app (Follow
  button in the bar for unfollowed wikis). **Never tried on real
  Fandom** (cloud sessions can't reach it): parser tests use hand-written
  markup from memory of Fandom's; `tools/mock-mediawiki.py` (port 8099,
  follow `http://localhost:8099`; http only for localhost) was seen
  working in Xvfb (infobox tabs, tabber, gallery, picture links).
  `NEBULA_FANDOM_LIVE=<wiki> cargo test live_api -- --nocapture` and
  `NEBULA_FANDOM_TEST=page.json` (a saved action=parse answer) for the
  owner to check real wikis.
  2026-11-19, against the real Bleach wiki (the "Nebula Reader" cloud
  environment allows bleach.fandom.com, attackontitan.fandom.com and
  static.wikia.nocookie.net): main pages are boxes (`portal_header` +
  body, generally a div whose first child's class names a header/
  heading/title: `box_header`), read as sections; the walk goes into
  columns and layout tables holding them (`holds_heading`, never into
  `read_whole` blocks: infoboxes, galleries, tabs, data tables). On
  Fandom, tables without a data class (`wikitable`, `article-table`…)
  that are see-through/borderless/one-column or hold pictures/boxes are
  layout (`is_layout_table`), their picture-and-name cells a gallery
  (`picture_cell`); figures linking to an article or site join picture
  rows (not thumbnails linking to their own file). Hidden: Discord
  widget, ad slots, hub footers (`animangafooter`, `jumpwikis`, and any
  `mw-parser-output` after the first); empty box sections dropped; a
  section of only pictures doesn't float them. Logos: `Site-logo.png`,
  then `Wiki-wordmark.png` (siteinfo's `Wiki.png` is gone on many wikis,
  e.g. Attack on Titan); `Wiki::banner` = the theme's background
  picture. "Your wikis" cards: banner (Cover) with the logo on it, or
  the accent colour; followed wikis are looked up again once a run
  (`WikiState::wikis_refreshed`, `WikiMsg::Refreshed`).
- Library menu (2026-11-03, unreleased): Settings → Library menu replaces
  the Wikipedia section: every source after All with up/down arrows and
  a switch (`Settings::menu()` = `menu_order` normalised, new sources
  placed after their default neighbour; `menu_hidden` for
  Local/Jellyfin/OPDS; Wikipedia/Fandom switches are `settings.wikipedia`
  / `settings.fandom`). Hiding a source only takes it out of the menu
  (All still shows everything). `LibrarySource::Fandom` (own icon
  `res/icons/ui/fandom.svg`, not Fandom's logo).
- Wikipedia tables (2026-11-02): rows are `app/table_row.rs` (`TableRow`:
  lays cells out at their own height, then all at the tallest, since an
  iced row can't fill height on a scrolling page); columns weighted by
  their longest text (`column_weights`: capped at 32, at least the longest
  word + 2); header cells get the grey band.
- Frosted glass (2026-11-02): outside theater mode the comic reader
  paints no background of its own with the Theme background (libcosmic's
  frame shows the window's, frosted on COSMIC); Black is black at
  `background_opacity` (slider shown for Black only); theater stays
  black. Books: `BookSettings::frosted` (on by default) applies only where
  the window is frosted (`App::window_frosted` = libcosmic
  `Core::frosted`), and the switch shows only then; System theme = no
  page background, others keep `FROSTED_TINT` (0.75) of their colour.
- Book reader's top bar: "Chapter n of m" counts only parts whose title
  names a numbered chapter (`epub::is_numbered_chapter`,
  `EpubBook::chapter_label`); others show their title.
- Windows pinch (2026-11-02, unreleased): pinch never zoomed on Windows
  (comic reader, Wikipedia viewer) because a precision touchpad's pinch is
  wheel messages with `MK_CONTROL` in the message but not Ctrl in the
  keyboard state, and winit reads `GetKeyState`. `platform/pinch.rs`
  hooks the WNDPROC (on `WindowOpened`) and marks Ctrl down for that one
  message, delta kept off a whole notch so it reads as touchpad. Type-
  checked only: the owner is to try it on Windows.
- Windows flicker/lag (2026-11-03, unreleased; the flicker is **confirmed
  fixed by DX12**: the owner ran 0.2.1 with `WGPU_BACKEND=dx12` on their
  Intel-only laptop and it was smooth; the lag is still unconfirmed): the owner
  sees the window flash black (often while wheel-scrolling Wikipedia
  articles) and the PC slow down when it's left open. iced asks wgpu for
  the HighPerformance adapter; on a two-GPU laptop that's the discrete
  GPU copying frames to the built-in one (black flashes, mostly Vulkan;
  the dGPU never sleeps). `platform::gpu_defaults` (Windows, start of
  `main`) sets `WGPU_POWER_PREF=low` and `WGPU_BACKEND=dx12` unless
  already set. `NEBULA_LOG=<file>` writes the log to a file (the Windows
  build has no console); iced logs the adapter as "Selected:". Also:
  ModifiersChanged reports that change nothing are dropped
  (`MODIFIERS` in app.rs; X11 sent 4 per wheel click, each rebuilding
  the page). Measured in Xvfb: memory flat over 400 wheel clicks on a
  60-section article (`Long article` in `tools/mock-mediawiki.py`),
  article layout ~5 ms in a debug build. If it still flickers, try
  `WGPU_BACKEND=vulkan` / `gl` and `ICED_PRESENT_MODE=fifo` to narrow it.
  The owner's laptop has Intel graphics only, so the cause there was
  wgpu picking Vulkan over DX12 (Intel's Windows Vulkan driver presents
  badly); `gpu_defaults` covers it.
- Wikipedia floats: `FloatFlow::place` narrows a paragraph for every float
  over its whole height (re-measured until stable), not only at its first
  line (Tropical Storm Linda's table ran over text). Wikipedia can't be
  reached from cloud sessions (proxy 403).
- `tools/check-targets.sh` type-checks Windows and macOS from Linux.
- Translations (2026-10-30, unreleased): Fluent via i18n-embed
  (`src/i18n.rs`, `i18n/<lang>/nebula_reader.ftl`, `i18n.toml`); every
  user-facing string is `fl!("id", var = value)`, English is the reference
  (a missing id doesn't compile). Settings → Appearance → Language
  (`Settings::language`, `None` = system; `i18n::select` also switches
  libcosmic's strings via fork patch 15). Dropdown labels live in
  `App::labels`, rebuilt on a language change. English and Spanish are
  complete (452 messages); tests check parse, ids and variables.
  `i18n/README.md` is the translator guide. Not translated yet: the
  .desktop and metainfo files.
- OPDS (2026-10-30, unreleased, **untested on real servers**; README and
  CONTRIBUTING say so): native like Jellyfin, no plugin system or provider
  docs (owner's call: only native code, contributors work from the code).
  `src/remote.rs` is the shared layer (`remote::Account` = Jellyfin | OPDS:
  range source, whole download, page stream, cover, ping, fetch_library,
  download_item); `jellyfin_view.rs` runs reader/sync/covers/offline/
  account rows for both, Jellyfin-only parts (progress, sessions, marks)
  match `RemoteAccount::Jellyfin`. Pages for both kinds should share
  code like this (owner, 2026-10-30). `src/opds.rs`: feeds (Atom 1.2,
  JSON 2.0), PSE + Divina (`PageSource::Web`), Basic auth only to the
  catalog's own host, accounts in `opds.json` (password stored, 0600),
  item links in `cache/opds/<account>.json`. Sync walks only the user's
  picked folders (`Account::roots`) level by level, 6 at once, depth 4,
  20 000 pages (too big = error, never a partial prune); series = feed,
  else `belongsTo`, else the name in titles. Keys
  `opds://opds-<fnv>/<o|s|f|b|r><fnv>`: never change the hash. UI:
  Settings → OPDS and `AppView::Catalog` (`opds_view.rs`: browse,
  search, Add to/Remove from Library). Progress stays local. No mock
  server yet (tests serve feeds in-process). Testing checklist: issue #12.
  Tried by the owner on Komga's demo (demo.komga.org, OPDS 2.0,
  demo@komga.org / komga-demo) 2026-11-02: series keyed by the
  `belongsTo` series link when given (`l<fnv>`, `Book::series_link`),
  server EPUB series skip metadata matching (`App::remote_books_only`).
  Kavita demo: demo.kavitareader.com, demouser / Demouser64 (read-only,
  OPDS URL with key from its user settings). Next: try Kavita.
- OPDS as a library or a catalog (2026-11-01, unreleased, after
  0.2.0-beta.1): `opds::Kind` per account, asked after Connect
  (`OpdsMsg::AddAs`, catalog recommended without a username). A catalog's
  key adds `\ncatalog` to the hash (a library's key is unchanged), it is
  never walked: `fetch_library` returns `Account::saved` (books downloaded
  from it, stored in opds.json with their links) as one root
  `<account>/downloads`, shown as "Downloads · <catalog>". The Catalog page
  for a catalog: list rows with thumbnails (memory only, `op.thumbs`),
  book pages (`BookPage`: editions, summary, related feeds; a feed that's
  one book opens as its page, as Gutenberg search results do), Download
  per edition. Removing, stopping or failing a catalog book's download
  forgets it (`forget_catalog_books`, called from `DlMsg::Remove` and
  `Finished`). Libraries ask before adding the start feed or a folder of
  1000+ books (`Confirm`). Tested against Gutenberg's real feed shapes
  (trimmed copies in opds tests); the owner is trying the look and feel
  with `cargo run`. Gutenberg's server is slow and sometimes answers 504.
  Tried by the owner on Gutenberg 2026-11-01 (issue #12 has the log).
  Connect tries the address without and then with its trailing slash
  (Gutenberg 403s `/ebooks.opds`). Facets (`Feed::facets`, sort/filter
  button rows, `OpdsMsg::Facet` replaces the trail's last URL) are built
  but untried: Gutenberg sends none. To test without touching the
  installed copy: `env XDG_CONFIG_HOME=~/.nebula-dev/config
  XDG_DATA_HOME=~/.nebula-dev/data XDG_CACHE_HOME=~/.nebula-dev/cache
  nice -n 19 cargo run -j 4` (config has a `cosmic` symlink for the theme).
- Book reader (2026-11-01): EPUB files holding several chapters are split
  at the contents' anchors (`RawToc::fragment`, `Parsed::Anchor`, at the
  shallowest level pointing into the file), so Gutenberg's Moby Dick is
  143 chapters, not 13. A touchpad swipe turns one page (`State::swipe`
  in `paged.rs`: locked until a 220 ms pause); fractional wheel lines
  (Windows touchpads) count as a swipe. "Opening book…" while an EPUB
  loads (`App::opening_book`).
  Links in book text (`Inline::link`, resolved to `file#id` or a web
  address; `EpubBook::anchors`/`chapter_for_link`): inside the book they
  open the chapter the anchor is in, at its first page; web and mailto
  links ask first (libcosmic `dialog()`, `App::book_link`), with "always
  for this book" kept in `Settings::open_links_from`. The paged view
  forwards mouse events to the text through its page windows
  (`State::column_cursor`), so a link takes the click before the page
  edges do, in one- and two-page layouts. Not yet: a link to a place
  inside a chapter (footnotes) opens that chapter's first page, not the
  spot. Debug builds optimise the text-layout crates (Cargo.toml
  `[profile.dev.package]`), so `cargo run` reads books at a usable speed.
- Contributions: the owner welcomes outside issues and PRs (2026-10-28).
  `CONTRIBUTING.md` (build steps, code map, an "Ideas to pick up" list to
  keep in step with the open items here), the README's Contributing
  section, issue forms in `.github/ISSUE_TEMPLATE/` and a PR template.
- Dependabot (2026-10-24): `.github/dependabot.yml` (weekly, crates
  grouped minor/patch, Actions grouped, libcosmic ignored); alerts and
  security-fix PRs switched on. How to handle the PRs: docs/DEVELOPING.md.
  First batch merged 2026-10-26 (PRs #1–#7: Actions v4→v7 etc., zip 9,
  rusqlite 0.40, ashpd 0.13, quick-xml, the minor group), plus what
  `cargo audit` still flagged: quick-xml 0.42 and h2 0.4.20. Code
  changes: zip `name()` returns a Result; quick-xml reports `&amp;` etc.
  as `Event::GeneralRef` (epub `event_text`) and hands out `str` from
  0.40; ashpd needs the `settings` feature.
  Second batch merged 2026-10-30 (PRs #8–#11: tokio, reqwest 0.13,
  windows-registry 0.100, compress-tools 0.16). reqwest stays on
  native-tls (0.13's default is rustls + bundled aws-lc), with "query" for
  ComicVine; checked against api.github.com. Unreleased. `cargo audit`
  leftovers are all from libcosmic/iced (lru via cryoglyph, memmap2 via
  xkbcommon, and unmaintained notices) or unbuilt (quick-xml 0.39).
- libcosmic: fork pinned at `e00716e` (patches 1–20 without 10, see
  Cargo.toml), merged with upstream through `b713738b` (2026-12-11; iced at
  911a6de5); 0.1.2 was built from
  tag `nebula-0.1.2`.
- Decisions: Continue Reading shows one card per series (the most recently
  touched chapter); a per-chapter shelf would be an option, not default.
- Open: Jellyfin book position isn't synced *from* the server yet; runtime
  window icons on Linux are dropped by an iced bug (`conversion::icon`
  builds a RawImage winit ignores); code signing; scan-group names like
  `Jaimini's~box~` aren't stripped.
