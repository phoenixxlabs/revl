# Architecture

## Launch

`src/main.rs` handles local commands before starting a child. `src/cli.rs` resolves the agent
from the environment, configuration or installed binaries. Pipes, print mode and agent utility
commands inherit the original streams. Interactive launches use a pseudo-terminal through
`portable-pty`. On Windows the backend is ConPTY.

The JSON in `assets/` is compiled into the executable. The host checks for file and local
date changes every 200 ms. Invalid edits leave the running configuration
intact. Defaults are written through a temporary file in the destination directory.

## Calendar

`holiday.rs` holds static palettes, motifs and labels. A command-line selection overrides
the file. Automatic selection considers active events only. The optional `next` mode also
considers upcoming events. Annual dates check the previous year for an active span and look ahead
through the next possible leap day. Exact dates never repeat. `holiday/dates.rs` computes
weekday rules and Gregorian Easter, detects the region and holds compact civil-date tables
for observances that follow other calendars. The calendar uses no network
requests. Only the selected design is carried into the compositor.

`config.rs` merges the intensity preset, theme defaults, file and command-line overrides.
It expands the full and compact band text and calculates particle colours once per configuration.
The launcher prepares Claude's settings separately. Christmas retains its winter theme and
spinner list. Other designs use the selected colours and their own phrases.

## Terminal loop

`src/host.rs` owns the PTY, terminal emulator, renderer and effect state. Two reader threads
feed a bounded queue of eight messages, each at most 16 KiB. A single loop applies input and
output in arrival order. The console guard restores the terminal on return or unwinding.

- `input.rs` handles split escape sequences, focus, mouse reports, hotkeys and bracketed paste.
  The band occupies one terminal row, so the host adjusts child dimensions and mouse coordinates together.
- `alacritty_terminal` parses child output, including synchronised updates. The host sends
  device and colour replies to the child and forwards title, notification and clipboard sequences.
- `screen.rs` copies visible terminal cells directly into the current frame. The renderer
  compares styles and characters against the previous frame, emits changed runs and swaps
  the buffers. A resize releases the old rows. Local scrollback defaults to 200 lines with
  a 40,000-cell budget. The budget scales with the requested depth up to one million cells.
  Alacritty allocates in 1,000-row batches. The host trims unused rows after a short history
  starts, so transient allocations can exceed the retained budget.
- `links.rs` maps UTF-8 byte offsets to terminal columns. It handles a wrapped URL with one
  extra row of scratch space. Linked cells share metadata where possible. Explicit OSC 8
  links take precedence.

## Animation

Screen changes trigger a fresh landmark scan. Between updates the compositor replays sparse
cell changes and link ranges over the terminal snapshot. Dense edits trigger a fresh scan to
bound cache growth. Claude’s rules and Codex’s prompt define the lower boundary. The greeting
is disabled in windows smaller than 30 columns or eight rows.

`effects.rs` handles the greeting, completed turns, lights and Codex backdrop.
`mascot.rs` recognises paired Claude header rows and dresses them in a costume. The head
keeps Claude's own colour and glyphs. Clothes recolour pixels Claude already fills, so the
outline never changes, and hats stay within nine columns on the row above. If the only
headroom is the greeting band, the hat can use the wire outside the label. The Codex mark checks text spans before placing an emblem.
`grok.rs` has its own scan. The host asks Grok for its `terminal` theme through the environment, which leaves
the background clear and uses only the 16 basic colours. The scan maps those to the holiday palette, finds
the rounded prompt box and keeps particles out of cards, menus and questions. Exact colours are never touched.
The selected design also drives static phrase lists in `holiday/voice.rs` and the light
string in `holiday/lights.rs`. Tests reject any phrase, particle set, visitor or light string
shared between built-in holidays. Christmas and Christmas Eve share Santa and the sleigh.
`snow.rs` caps particles at 400 and bounds each drift by the width of its ledge.
`sprites.rs` draws two pixel rows per terminal cell from static patterns. Each flyby has
a seven-row path and at most eight falling items. Visitors leave when text occupies their route.
`--preview` renders a still with the same drawing code and a fixed seed.

### Measuring memory on Windows

Run `cargo test --release --locked --test memory -- --ignored --exact wrapper_memory --nocapture`.
The test starts three independent 160×45 sessions with synthetic output and updates disabled.
It samples the wrapper PID at idle, after 80 rows and after 3,000 rows. Compare the median
private bytes at each stage. Working set also includes shared resident pages and can fluctuate
with memory pressure. These samples exclude the child process and ConPTY and do not measure peaks.

One Windows x64 comparison using release builds gave the following three-run medians for
private memory. Both columns used the default configuration for that build.

| Rows printed | 0.4.4 (`cc8a269`) | Holiday build |
| ---: | ---: | ---: |
| 0 | 4.70 MiB | 4.48 MiB |
| 80 | 8.68 MiB | 5.35 MiB |
| 3,000 | 12.42 MiB | 5.35 MiB |

Scrollback accounts for most of the difference after 3,000 rows. Repeating the workload
with the holiday build and `"scrollback": 2000` used 12.41 MiB. Setting it to zero used
4.43 MiB. These are measurements for this workload, not process memory limits.

## Sessions and updates

`sessions.rs` sorts metadata in batches of 256 paths and keeps the newest requested matches
in a heap. A reusable buffer reads at most 96 KiB from each candidate transcript and streams
the Codex title index, skipping records larger than 96 KiB. On exit, the host drains
pending PTY writes and checks the last terminal line for the agent’s resume UUID.
That ID takes priority over an explicit resume argument. Otherwise a unique main
session modified since launch is required. Codex child rollouts can identify their
session directly or through at most eight parent links. Independent forks remain
selectable. These lookups never rewrite transcripts.
Grok keeps its sessions in a database, so `revl --grok sessions` runs its own list command.

`update.rs` caches versions separately from user settings. It checks versions in the
background and offers agent updates before the console enters raw mode.
