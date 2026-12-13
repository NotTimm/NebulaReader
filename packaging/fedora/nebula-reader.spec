# Fedora / COPR spec: builds from the release's source tarball plus its
# vendor tarball (packaging/fedora/make-vendor.sh, attached to every
# release), offline, with Fedora's Rust macros. The GitHub .rpm comes from
# packaging/build-rpm.sh instead. Keep Version in step with Cargo.toml
# (the release workflow checks).

# CI already runs `cargo test --release --locked` on every push and before
# COPR is triggered; keep `%%cargo_test` off by default so COPR doesn't link
# the full test binary a second time per chroot (pass `--with check` to run).
%bcond check 0

# Fedora's defaults (-Cdebuginfo=2 -Ccodegen-units=1) combined with LTO over
# libcosmic/wgpu/iced turn COPR builds into multi-hour jobs. Line-table
# debuginfo keeps crash backtraces intact while parallel codegen cuts build
# time dramatically.
%global rustflags_debuginfo 1
%global rustflags_codegen_units 16

Name:           nebula-reader
Version:        0.2.4
# The release tag and file names use the upstream form (0.2.0-beta.1).
%global upstream_version %(echo %{version} | tr "~" "-")
Release:        1%{?dist}
Summary:        Comic, manga and ebook reader with Jellyfin support

SourceLicense:  GPL-3.0-only
# The app (GPL-3.0-only) plus the crates built into it, from
# %%cargo_license_summary in the build log; refresh when dependencies change:
# (Apache-2.0 OR MIT) AND BSD-3-Clause
# (MIT OR Apache-2.0) AND Unicode-3.0
# 0BSD OR MIT OR Apache-2.0
# Apache-2.0
# Apache-2.0 AND MIT
# Apache-2.0 OR BSL-1.0
# Apache-2.0 OR GPL-2.0-only
# Apache-2.0 OR MIT
# Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
# BSD-2-Clause
# BSD-2-Clause OR Apache-2.0 OR MIT
# BSD-3-Clause
# BSD-3-Clause OR Apache-2.0
# BSD-3-Clause OR MIT OR Apache-2.0
# BSL-1.0
# CC0-1.0
# CC0-1.0 OR MIT-0 OR Apache-2.0
# GPL-3.0-only
# ISC
# MIT
# MIT OR Apache-2.0
# MIT OR Apache-2.0 OR CC0-1.0
# MIT OR Apache-2.0 OR LGPL-2.1-or-later
# MIT OR Apache-2.0 OR Zlib
# MIT OR LGPL-3.0-or-later
# MIT OR Zlib OR Apache-2.0
# MPL-2.0
# Unicode-3.0
# Unlicense OR MIT
# Zlib
# Zlib OR Apache-2.0 OR MIT
License:        (Apache-2.0 OR MIT) AND BSD-3-Clause AND (MIT OR Apache-2.0) AND Unicode-3.0 AND (0BSD OR MIT OR Apache-2.0) AND Apache-2.0 AND Apache-2.0 AND MIT AND (Apache-2.0 OR BSL-1.0) AND (Apache-2.0 OR GPL-2.0-only) AND (Apache-2.0 OR MIT) AND (Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT) AND BSD-2-Clause AND (BSD-2-Clause OR Apache-2.0 OR MIT) AND BSD-3-Clause AND (BSD-3-Clause OR Apache-2.0) AND (BSD-3-Clause OR MIT OR Apache-2.0) AND BSL-1.0 AND CC0-1.0 AND (CC0-1.0 OR MIT-0) AND (CC0-1.0 OR MIT-0 OR Apache-2.0) AND GPL-3.0-only AND ISC AND MIT AND (MIT OR Apache-2.0) AND (MIT OR Apache-2.0 OR CC0-1.0) AND (MIT OR Apache-2.0 OR LGPL-2.1-or-later) AND (MIT OR Apache-2.0 OR Zlib) AND (MIT OR LGPL-3.0-or-later) AND (MIT OR Zlib OR Apache-2.0) AND MPL-2.0 AND Unicode-3.0 AND (Unlicense OR MIT) AND Zlib AND (Zlib OR Apache-2.0 OR MIT) AND bzip2-1.0.6
URL:            https://github.com/NotTimm/NebulaReader
Source0:        %{url}/archive/v%{upstream_version}/NebulaReader-%{upstream_version}.tar.gz
Source1:        %{url}/releases/download/v%{upstream_version}/%{name}-%{upstream_version}-vendor.tar.xz

%global app_id io.github.NotTimm.NebulaReader

BuildRequires:  cargo-rpm-macros >= 26
BuildRequires:  gcc
BuildRequires:  gcc-c++
BuildRequires:  pkgconfig(libarchive)
BuildRequires:  pkgconfig(xkbcommon)
BuildRequires:  pkgconfig(wayland-client)
BuildRequires:  pkgconfig(openssl)
BuildRequires:  pkgconfig(libzstd)
BuildRequires:  desktop-file-utils
BuildRequires:  libappstream-glib

# dlopen()ed by winit on X11 sessions, so the automatic requires miss it.
Recommends:     libxkbcommon-x11

%description
Nebula Reader reads comic book archives (CBZ and CBR), manga and comic
series folders, and EPUB books, from local folders and Jellyfin servers.
It keeps a library with covers and reading progress, shows one or two
pages at a time with zoom, theater mode and full screen, and can look up
metadata on AniList and ComicVine. It follows the COSMIC, KDE or GNOME
look.

%prep
%autosetup -n NebulaReader-%{upstream_version} -p1 -a1
%cargo_prep -v vendor
# %%cargo_prep only redirects crates.io; libcosmic and its git
# dependencies are vendored too.
cat cargo-vendor-git.toml >> .cargo/config.toml

%build
# Updates come from the repositories: no GitHub check, and About says so.
export NEBULA_DISTRO="Fedora package"
# Link Fedora's libzstd: zstd-sys's bundled copy, built with Fedora's
# flags (-flto), fails to link (undefined FSE_readNCount, HUF_readStats).
export ZSTD_SYS_USE_PKG_CONFIG=1
%cargo_build
%{cargo_license_summary}
%{cargo_license} > LICENSE.dependencies
%{cargo_vendor_manifest}

%install
install -Dpm0755 target/rpm/%{name} %{buildroot}%{_bindir}/%{name}
install -Dpm0644 res/%{app_id}.desktop %{buildroot}%{_datadir}/applications/%{app_id}.desktop
install -Dpm0644 res/%{app_id}.metainfo.xml %{buildroot}%{_metainfodir}/%{app_id}.metainfo.xml
for png in res/icons/hicolor/*/apps/%{app_id}.png; do
    install -Dpm0644 "$png" "%{buildroot}%{_datadir}/icons/${png#res/icons/}"
done

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/%{app_id}.desktop
appstream-util validate-relax --nonet %{buildroot}%{_metainfodir}/%{app_id}.metainfo.xml
%if %{with check}
export NEBULA_DISTRO="Fedora package"
export ZSTD_SYS_USE_PKG_CONFIG=1
%cargo_test
%endif

%files
%license LICENSE LICENSE.dependencies cargo-vendor.txt
%doc README.md
%{_bindir}/%{name}
%{_datadir}/applications/%{app_id}.desktop
%{_metainfodir}/%{app_id}.metainfo.xml
%{_datadir}/icons/hicolor/*/apps/%{app_id}.png

%changelog
* Sun Dec 13 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.4-1
- Series page: one scrolling page, Back to top button, cleaner details
- Momentum scrolling in lists and on comic pages
- Two-page spreads joined at the spine, zooming and panning as one
- Labelled details for catalog books
- Privacy policy; libcosmic and all dependencies updated

* Thu Nov 19 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.3-1
- Right-to-left (manga) reading mode (R), remembered per series
- Dual-page cover-page solo toggle and chapter-aware spread alignment
- Local CB7 and CBT archive support
- Layered frosted glass cards for Wikipedia, Fandom, OPDS, and banners
- Faster big libraries: off-thread reloads and cached sorted shelves
- Copy diagnostic info button in Settings -> About
- Security and archive hardening (Windows ShellExecuteW, atomic secret writes, archive bounds)
- Faster RPM/COPR builds with ThinLTO and parallel codegen

* Thu Nov 19 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.2-1
- Fandom wikis (opt-in): follow wikis, main pages, search, articles
- Settings -> Library menu: order and switch the menu's sections
- Fit to Width no longer jumps to the top; Space, Space keeps the place
- Windows: Direct3D 12, and Mica or Acrylic on Windows 11
- libcosmic updated

* Thu Nov 19 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.2~beta.4-1
- Windows 11: Mica or Acrylic behind the window (no change on Linux)

* Thu Nov 19 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.2~beta.3-1
- Fandom: main pages read like the site (boxes as sections, picture rows)
- Fandom: wiki cards with the wiki's own banner and logo
- libcosmic updated

* Tue Nov 17 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.2~beta.2-1
- Fit to Width no longer jumps back to the top of the page while scrolling
- Fit to Width off and on again returns to the same place on the page
- libcosmic updated

* Tue Nov 03 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.2~beta.1-1
- Fandom wikis, opt-in: follow wikis and read them like Wikipedia
- Settings: Library menu to order and switch the menu's sections
- Windows: draw with Direct3D 12 (no more black flicker)

* Mon Nov 02 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.1-1
- OPDS: adding a page inside a catalog adds the catalog from its start
- OPDS shows in the library's source menu as soon as a catalog is added

* Mon Nov 02 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.0-1
- OPDS catalogs, as a library (Komga, Kavita...) or a catalog (Gutenberg)
- Wikipedia, opt-in: the main page as the site shows it, articles in 30
  languages, selectable text, smooth scrolling
- Translations (English, Spanish); twelve colour themes
- Book reader: real chapters, working links, one page per swipe
- Arrow keys scroll zoomed comic pages; Windows touchpad pinch zooms

* Mon Nov 02 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.0~beta.4-1
- Wikipedia in 30 languages, text selection and copying, smooth scrolling
- Wikipedia keeps your place; arrow keys scroll; C toggles the contents
- Windows touchpad pinch zooms

* Mon Nov 02 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.0~beta.3-1
- Wikipedia, opt-in: main page, search and articles laid out like the site
- OPDS catalog shelves in the library; catalog descriptions kept on downloads

* Mon Nov 02 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.0~beta.2-1
- OPDS catalogs can be added as a catalog: browse, search, download
- EPUB chapters split at the contents, links in books work
- Beta versions toggle for self-updating installs, more colour themes

* Sun Nov 01 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.2.0~beta.1-1
- OPDS catalogs as a library source (untested on real servers)
- Translations: English and Spanish, language setting
- Up and Down scroll a zoomed or fitted comic page

* Wed Oct 28 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.1.16-1
- Continue Reading shows series started on the Jellyfin server
- Link the system libzstd

* Wed Oct 28 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.1.15-1
- Convert to CBZ removed; Jellyfin CBRs say when their page index is created
- libcosmic synced with upstream; dependency and security updates

* Fri Oct 23 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.1.13-1
- Ctrl + mouse wheel scrolls a zoomed comic page (Ctrl + Shift: sideways)

* Wed Oct 21 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.1.12-1
- Fit to Width (Space) for comics
- Faster Jellyfin opening and page turns, less memory per page
- Dark mode no longer turns light when a check fails

* Tue Oct 20 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.1.11-1
- First COPR build: no GitHub update check, updates come through dnf

* Tue Oct 20 2026 Tim Singel <gamer.tdogtim@gmail.com> - 0.1.10-1
- First Fedora spec
