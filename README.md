<img src="assets/brand/kitab-1024.png" width="88" alt="Kitab Reader" />

# Kitab Reader · amanfucci fork

Kitab is a native desktop reader for PDFs, ebooks, comics, Markdown, and other documents. This repository is a **divergent fork** of [t21dev/kitab](https://github.com/t21dev/kitab), derived from the upstream 1.9.0 snapshot. It has its own changes, release tags, and Ubuntu release workflow. The original Kitab Reader was created by [t21 dev](https://github.com/t21dev) and [TriptoAfsin](https://github.com/TriptoAfsin).

[Alessandro Manfucci (amanfucci)](https://github.com/amanfucci) co-authored the fork’s linked collection and configuration features. [Fork implementation](https://github.com/amanfucci/kitab/commit/aa27d4d4d2e4d8d68c6f07e0d11378409efa1ea4)

[Download for Ubuntu 22.04](https://github.com/amanfucci/kitab/releases/tag/kitab-ubuntu-v1.10.1) · [Changelog](CHANGELOG.md) · [License](LICENSE)

## Changes in this fork

| Feature | How it works |
| --- | --- |
| External configuration | On installed Linux builds, Kitab keeps editable settings and path overrides under `$XDG_CONFIG_HOME/kitab`, usually `~/.config/kitab`. See [Configuration files](#configuration-files). |
| Collection sorting | Open a collection and choose **Sort by**. Filename, document name, last modified, and last read are available in either direction. Each collection remembers its own choice. |
| Filename display | Use **Settings → Home → Show filenames** to switch library labels on Home and in search between filenames and recorded document titles. Kitab uses the filename when a title is unavailable. |
| Linked collections | Choose **+ From folder** on Home. A link icon identifies the resulting collection. Kitab checks its source folder and subfolders at startup and roughly every 30 seconds while open. |
| Sync all | Use **Sync all** on Home to refresh linked collections and scan watched folders immediately. |

Last read uses the last recorded opening. Unread documents sort to the end. Existing one-time folder imports remain manual because the earlier version did not store their source paths. To link one of those folders, use **+ From folder** with the original directory.

A linked collection follows adds, renames, and removals from its source. Kitab retains files on disk, reading history, and manually added entries. An unavailable or incomplete scan preserves the previous collection. Scans skip hidden entries and symlinks, look up to eight levels below the source, and accept up to 20,000 documents per scan.

### Fork screenshots

Captured from the Ubuntu release using a sample library. The link icon appears beside **Field Notes**. **Sync all** and the collection’s **Sort by** menu are to its right.

![Home with the Field Notes linked collection selected, Sync all visible, and the Sort by menu open](docs/screenshots/fork-linked-collection.png)

The **Show filenames** switch is under **Settings → Home**.

![Kitab Home settings with the Show filenames switch enabled](docs/screenshots/fork-show-filenames.png)

### AI-assisted development

OpenAI Codex assisted with implementing the fork’s collection and configuration features, writing regression tests and documentation, setting up the Ubuntu release workflow, and preparing this README. The screenshots are captures of the running release. The 1.10.0 Ubuntu 22.04 release workflow ran 233 tests successfully, with two ignored. [Implementation and workflow changes](https://github.com/amanfucci/kitab/compare/b293d45...f7b7e19) · [GitHub Actions run](https://github.com/amanfucci/kitab/actions/runs/46635078877)

The fork’s configuration, sorting, and synchronization features operate locally. See the [privacy policy](PRIVACY.md) for what Kitab stores and when it connects to the internet.

## Download and install

The fork publishes **Ubuntu 22.04 x86-64** builds. Choose from the assets on the [1.10.1 release page](https://github.com/amanfucci/kitab/releases/tag/kitab-ubuntu-v1.10.1).

| Asset | Use |
| --- | --- |
| `Kitab_1.10.1_amd64.deb` | Install with `sudo apt install ./Kitab_1.10.1_amd64.deb`. |
| `Kitab_1.10.1_x86_64.tar.gz` | Extract the archive and run `./install.sh` in the extracted directory. |
| `kitab-1.10.1-ubuntu22.04-x86_64` | Mark the standalone executable with `chmod +x` and run it directly. |
| `SHA256SUMS.txt` | Verify a downloaded asset with `sha256sum --ignore-missing --check SHA256SUMS.txt` from the download directory. |

The fork’s packages are unsigned. The inherited in-app update check still points to upstream. Use [this fork’s releases](https://github.com/amanfucci/kitab/releases) for fork updates. Windows, macOS, and other upstream packages are available from the [upstream release page](https://github.com/t21dev/kitab/releases).

## Reader screenshots

![Three tabs open, a PDF with its contents in the sidebar, the quick dock and the status bar](docs/screenshots/reader-pdf.png)

| Books, set in your typeface | Math in Markdown |
| --- | --- |
| ![An EPUB in sans with wide margins and roomy lines](docs/screenshots/book-typography.png) | ![Fractions, an integral, a matrix and a sum, typeset](docs/screenshots/markdown-math.png) |

| Mermaid diagrams | Command palette |
| --- | --- |
| ![A flowchart drawn in the theme's colours](docs/screenshots/markdown-mermaid.png) | ![The palette filtered to the zoom commands](docs/screenshots/command-palette.png) |

---

## What it opens

| Format | Notes |
| --- | --- |
| PDF | Password-protected files too. Links, contents, text selection, annotations already in the file |
| EPUB | Flowing and fixed-layout, right-to-left books, every script your system has fonts for |
| MOBI, FB2, TXT | Flow like EPUB, in your typeface and text size. Type into a TXT to edit it |
| CBZ, CBR, CB7 | Comics, page by page, whatever archive they're really in (WebP pages too). A plain ZIP, RAR or 7z of pictures opens the same way from inside Kitab |
| DjVu | Scanned books at their own page size; search, select and read aloud when the scan has a text layer; contents from its bookmarks |
| XPS | Pages at their own size |
| Markdown | Tables, task lists, footnotes, code with syntax colours, math, Mermaid diagrams, frontmatter |
| JSON, logs, INI, `.env` | Open in an editor with line numbers, syntax colours, find and Ctrl+S; JSON folds. Never added to Home |
| MDX | Read as its Markdown: imports and comments hidden, components' Markdown shown, nothing run |
| AsciiDoc | `.adoc` and `.asciidoc`, read like Markdown: sections and outline, admonitions, tables, lists, listings with syntax colours, footnotes, cross references, attributes and `ifdef`, STEM math and Mermaid. `include::` shows as a link to the file |

Kitab is a document reader, so it leaves image files to your image viewer.

## Features

**Reading**
- Each page keeps its own size and shape, so mixed portrait and landscape PDFs look right
- Fit width, fit page, actual size, Ctrl+wheel zoom and rotation; choose how new documents open
- One page across, two side by side, or a book's spreads with the cover alone (Ctrl+6, Ctrl+7, Ctrl+8)
- Page colour: the document's own, dark pages, or your theme's paper and ink
- Smooth scrolling with the mouse wheel and the keys, at the screen's full refresh rate or 60 frames a second to save CPU (or off)
- Touch screens on Windows: drag to scroll, pinch to zoom
- Remembers the page, zoom and layout of every file, and reopens your tabs after a restart (or starts on Home, or the last file)
- Find (Ctrl+F) with match case and whole word, hits highlighted on the page
- Read aloud (Ctrl+Shift+U) with your system's voices, Markdown too. The dock's speaker opens play, pause, a sentence back or on, and the speed, tone and voice, which change as it reads. The word being read is marked and the pages follow (or stay put)
- Contents (with folding sections), page thumbnails, bookmarks (Ctrl+D) and your marks, all in the sidebar; search the contents and bookmarks as you type
- A PDF's own page labels (i, ii, 1, 2…) in the page box, status bar and contents, and Go to page takes them
- Unsaved form fields and Markdown edits survive a crash: Kitab offers them back when it opens
- PDFs reload by themselves when another program changes them
- Back and forward through where you've been, with Alt+Left and the mouse's side buttons
- Presentation mode (F5): one page at a time, full screen on black; type a page number to jump, B or W to blank the screen
- Focus mode (F11) hides everything but the page; Esc brings it all back

**Books**
- Pages re-flow to fill the window, and zoom changes the text size
- Typeface (the book's own, serif, sans or mono), line spacing and margins
- Right-to-left books turn the other way, and fixed-layout books keep their spreads
- Comics can read right to left, for manga

**Markdown**
- Reads like a document, not a code file, with an outline in the sidebar
- Math typeset natively, Mermaid diagrams drawn in your theme's colours
- Edit beside a live preview (Ctrl+E), and it reloads when another editor saves the file
- Choose the typeface for code
- READMEs look as they do on GitHub: HTML images keep their width and height, and `align="center"` and `<center>` are followed
- AsciiDoc files open the same way, with the same outline, editor and live reload

**Marks and notes**
- Highlight, underline or strike through text, add notes and text boxes
- Pen, highlighter, lines, arrows, rectangles and ellipses, in any colour you can type as hex
- Ctrl+S saves marks into the PDF as standard annotations, which other readers show too, or save a copy with them and leave the original as it is
- Fill in PDF forms: checkboxes, radio buttons, lists and text fields, with undo
- Export your marks to Markdown or CSV

**Library**
- Home shows your books as covers or a list, on shelves: Recent, All, Favourites, In progress, Finished and your own collections
- Watched folders and linked collections bring documents into the library. See [Changes in this fork](#changes-in-this-fork).
- At the end of a book, go on to the next file in its folder
- Library search finds words inside every document you've opened, and books by title, author or file name
- Reading stats: time read today and this week, your streak, and a bar per day
- Remove a book from Home, or Locate… one that moved (its place, bookmarks and marks follow it)

**PDF tools, on your machine**
- Print (Ctrl+P) through the system's own print dialog: all pages, this page or a range, fit to paper or actual size
- Sign PDFs with a certificate file (.pfx, .p12), and see signatures checked when a PDF opens
- Page tools: delete, move or turn pages, compress (pictures scaled down to Balanced or Smallest, or Same quality), add page numbers or a watermark
- Save pages as a new PDF, merge PDFs, save a page as PDF, image or text
- Export any document (PDF, EPUB, MOBI, FB2, XPS) as Markdown, with its pictures beside it, or as plain text
- Split view: two documents side by side

**Keyboard and look**
- SumatraPDF's shortcuts where it has one, and a `keymap.json` for your own
- A command palette (Ctrl+K) that finds commands, open tabs, recent files and headings
- Ten themes (Dark, Gray, Light, Paper, Sand, Linen, Ink, Nord, Noctua, Vampire), any accent colour, three densities; it can follow the system's light and dark mode
- A quick dock you can move to any edge, choose the buttons of, or tuck away
- An optional menu bar (File, Edit, View, Go, Tools, Help) with Alt-key access, off until you turn it on; on macOS the same menus are in the system menu bar
- In 12 languages, following your computer's language: English, Español, Português, Français, Deutsch, বাংলা, हिन्दी, 日本語, 简体中文, 繁體中文, العربية and اردو (Arabic and Urdu read right to left). The menus, command palette and Settings are translated so far; [help translate](#translating)

**Windows**
- One window: double-clicking another file opens it as a tab
- Page thumbnails in File Explorer, and Settings to make Kitab the default app per file type

**Coming next:** an accessibility pass for screen readers, a short first-run tour, code-signed downloads, and WinGet and Flathub listings. The [roadmap](docs/PLAN.md#12-roadmap) has the order.

## Configuration files

On installed Linux builds, Kitab reads and writes `settings.json` in `$XDG_CONFIG_HOME/kitab`, or `~/.config/kitab` if the variable is unset, empty, or relative. Quit Kitab before editing the file. On first launch, settings from the previous data folder are carried forward if present. The keyboard shortcut editor writes `keymap.json` in the same config directory and carries forward existing shortcuts when you open it. Portable builds use the `data/` directory beside the binary. Windows and macOS use their existing Kitab data directory.

In the same config directory, edit `paths.json` to override the library database file (`library`), cover cache directory (`covers`), or trusted certificate directory (`trusted_certs`). Each key accepts an absolute path or `null` for the default under Kitab's data directory. Restart Kitab after editing. To move an existing library or certificates, quit Kitab and move the data to the new path before restarting.

## Command line, for scripts and AI agents

Installing Kitab also installs the `kitab` command (an option in the Windows installer, on by default; Settings › Advanced › Command line turns it on or off later). It does what Kitab's own tools do, from a terminal, and it's built for AI agents such as Claude Code and Codex: every command has `--json` output, stable exit codes and help with examples, and it never changes the files you give it.

```sh
kitab markdown report.pdf -o report.md          # headings, lists and pictures, ready for an LLM
kitab search thesis.pdf "error rate" --json     # every hit with its page number
kitab pages keep scan.pdf 1-3,7 -o short.pdf    # keep, delete, rotate, move or insert pages
kitab merge a.pdf b.pdf -o both.pdf
kitab compress big.pdf --quality smallest -o small.pdf
kitab annotate paper.pdf highlight --page 3 --text "main result" -o marked.pdf
kitab sign contract.pdf --key me.pfx --key-password-env PFX_PASS --page 2 --rect 72,700,272,760 -o signed.pdf
```

`kitab --help` lists everything: `info`, `text`, `markdown`, `search`, `render`, `pages`, `merge`, `split`, `compress`, `password`, `images-to-pdf`, `images`, `watermark`, `number`, `annotate`, `annotations`, `sign` and `verify`.

**For AI agents:** `kitab agent-skill --install claude` (or `codex`, `agents`, or a folder) installs the [Kitab skill](skills/kitab/SKILL.md), which tells an agent when and how to use the command. A Markdown copy of a PDF is far smaller for a model to read than the PDF's page images, and page numbers come back exact. [docs/llms.txt](docs/llms.txt) has the same in the llms.txt format.

## Privacy

Your files stay on your computer, and there is no account, no analytics and no telemetry. Kitab connects to the internet on its own for one thing: shortly after start-up and every six hours, it asks kitab.t21.dev and GitHub for the latest version number. Settings › About turns that off. Links you click open in your browser. The details are in [PRIVACY.md](PRIVACY.md).

## Build from source

You need Rust stable (see `rust-toolchain.toml`), Python 3, and libclang for the MuPDF bindings (install LLVM and, if the build can't find it, set `LIBCLANG_PATH` to the folder that holds `libclang`). On Windows you also need the Visual Studio C++ build tools.

```bash
git clone https://github.com/amanfucci/kitab.git
cd kitab
python tools/patch_gpui.py       # once: makes vendor/gpui-0.2.2, the patched GPUI the workspace builds against
cargo run -p kitab -- tests/fixtures/pdf/01-text-outline.pdf
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
python tools/check_source.py     # licence headers, no colour literals outside kitab-theme
cargo deny check
```

The [Ubuntu release workflow](.github/workflows/ubuntu-release.yml) lists the Ubuntu build dependencies and runs the fork’s tests and packaging.

Release packages: `python tools/build_release.py`, then `python tools/package.py <version>` (an installer, portable zip, dmg, or on Linux the .tar.gz, .deb, .rpm and .AppImage). The Flatpak builds offline from `packaging/flatpak/dev.t21.kitab.yml`; its header lists the steps.

The tests read a corpus of PDF, EPUB, Markdown and AsciiDoc fixtures with an `expected.json` oracle. To rebuild it:

```powershell
python -m venv tests\fixtures\tools\.venv
tests\fixtures\tools\.venv\Scripts\pip install -r tests\fixtures\tools\requirements.txt
tests\fixtures\tools\.venv\Scripts\python tests\fixtures\tools\generate_fixtures.py --large
tests\fixtures\tools\.venv\Scripts\python tests\fixtures\tools\verify_fixtures.py
```

## Repository

```
crates/
  kitab          the app: start-up, first frame, adapters
  kitab-ui       GPUI views: shell, tabs, reader, sidebar, settings
  kitab-mupdf    MuPDF on a pool of worker threads
  kitab-md       Markdown and AsciiDoc parsing, sanitising, highlighting, math
  kitab-store    the library database (SQLite), forward-only migrations
  kitab-theme    colour tokens and the themes
  kitab-os       Windows, macOS and Linux glue: data folder, file types, single instance
  kitab-shell    the File Explorer thumbnail provider
  kitab-bench    start-up and scroll benchmarks against SumatraPDF
  kitab-cli      the kitab command (bin\kitab.exe on Windows)
skills/kitab/    the agent skill for the kitab command
docs/PLAN.md     decisions, architecture, performance budgets, roadmap
docs/perf/       benchmark runs against SumatraPDF
DESIGN.md        the design system: tokens, depth, type, components, motion
```

## Contributing

Commits follow [Conventional Commits](https://www.conventionalcommits.org/), every user-visible change adds a line to [CHANGELOG.md](CHANGELOG.md), and a bug fix comes with a test that fails without it.

### Translating

You can translate Kitab without knowing Rust. Each language is one JSON file in [`assets/locales/`](assets/locales), mapping Kitab's English to your language, and the app picks up every file there by itself.

Every translation below is a first draft and needs a native speaker's review. A pull request that fixes one is very welcome.

| Language | File |
|---|---|
| English | built in |
| Español (Spanish) | [`es.json`](assets/locales/es.json) |
| Português (Brasil) | [`pt-BR.json`](assets/locales/pt-BR.json) |
| Français (French) | [`fr.json`](assets/locales/fr.json) |
| Deutsch (German) | [`de.json`](assets/locales/de.json) |
| বাংলা (Bangla) | [`bn.json`](assets/locales/bn.json) |
| हिन्दी (Hindi) | [`hi.json`](assets/locales/hi.json) |
| 日本語 (Japanese) | [`ja.json`](assets/locales/ja.json) |
| 简体中文 (Simplified Chinese) | [`zh-CN.json`](assets/locales/zh-CN.json) |
| 繁體中文 (Traditional Chinese) | [`zh-TW.json`](assets/locales/zh-TW.json) |
| العربية (Arabic, right to left) | [`ar.json`](assets/locales/ar.json) |
| اردو (Urdu, right to left) | [`ur.json`](assets/locales/ur.json) |

Run `python tools/check_i18n.py` to see how complete each one is.

```
python tools/check_i18n.py                  # how complete each language is
python tools/check_i18n.py --fill zh-CN     # add what zh-CN is missing, blank, to translate
python tools/check_i18n.py --new ja "日本語"  # start a new language
```

Blank entries show in English, so a partly translated language still works. Translate a few, open a pull request, and add your name to `"@translators"` in the file. [docs/translating.md](docs/translating.md) has the details, including how to make new UI text translatable.

## Support upstream

This project is free and open source. If it saves you time, you can support [Team 21](https://t21.dev) on [Patreon](https://www.patreon.com/triptex). It pays for code signing, app store fees and servers. In Bangladesh? You can support in taka on [SupportKori](https://www.supportkori.com/triptex).

## Licence

Kitab is free software under the [GNU AGPL 3.0 or later](LICENSE).

Built on [MuPDF](https://mupdf.com/) by Artifex (AGPL), [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) by Zed Industries, [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark), [syntect](https://github.com/trishume/syntect), [mermaid-svg](https://github.com/xmiksay/mermaid) and [resvg](https://github.com/linebender/resvg). The Nord theme's colours come from [Nord](https://www.nordtheme.com/). The full list is in [NOTICE](NOTICE).

Kitab Reader is made by [t21 dev](https://github.com/t21dev) and [TriptoAfsin](https://github.com/TriptoAfsin).
