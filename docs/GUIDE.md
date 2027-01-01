# Using Revl

## Installation

Run [Revl Setup for Windows](https://github.com/phoenixxlabs/revl/releases/latest/download/revl-setup.exe)
and open a new terminal. Setup installs in `%LOCALAPPDATA%\Programs\PhoenixxLabs\revl`
and registers an entry under **Settings → Apps → Installed apps**. Uninstalling keeps your
configuration and agent sessions. If an older installation takes precedence, check
`Get-Command revl -All` in PowerShell.

For a portable copy, extract the ZIP on the [Releases page](https://github.com/phoenixxlabs/revl/releases/latest)
and run `.\revl.exe --safe` in that folder. To verify Setup manually, compare
`Get-FileHash .\revl-setup.exe -Algorithm SHA256` with the first field of `revl-setup.exe.sha256`.

On Linux or macOS, run `uname -m`. Choose x64 for `x86_64` and ARM64 for
`arm64` or `aarch64`. Download the ZIP and its matching `.sha256` file from
[Releases](https://github.com/phoenixxlabs/revl/releases/latest). For example,
on Apple silicon, run `shasum -a 256 -c revl-macos-arm64.zip.sha256` before
extracting. On Linux, use `sha256sum -c` with the corresponding checksum file.
Run the included `./revl` or follow the [per-user instructions](../README.md#install-on-macos-or-linux).
To remove that installation, delete only `~/.local/bin/revl`. Configuration remains
in `~/.revl`. macOS downloads are not notarized. To build from a source checkout
with stable Rust, a C toolchain and CMake, run `cargo install --locked --path .`.

## Commands

| Command                 | What it does                                           |
| ----------------------- | ------------------------------------------------------ |
| `revl`                  | Detect installed agents on first use, then use saved choices |
| `revl --setup`          | Choose the default agent and permission mode again |
| `revl -b` or `revl -y` | Enable YOLO for one interactive session |
| `revl --codex` or `revl --grok` | Codex or Grok Build instead (`--claude` switches back) |
| `revl --resume [id]`    | Resume a session, with a picker when no id is given    |
| `revl --continue`       | Continue the most recent session (`--last` also works) |
| `revl sessions [--all]` | List sessions in this folder or use `--all` for every folder       |
| `revl --safe`           | Keep the agent's own permission prompts                |
| `revl --revl-default`   | Show or set what plain `revl` does (see below)         |
| `revl --holidays`       | List built-in and configured holidays and their next dates |
| `revl --holiday NAME`   | Pin a holiday for one run, use `auto` for today or `next` for a countdown |
| `revl --today`     | List all matching holidays and the automatic choice |
| `revl --preview`   | Print a single frame locally without opening an agent |
| `revl --flyby --visit`  | Call the chosen holiday’s flyby and visitor |
| `revl --sleigh`         | Send the sleigh across right away                      |
| `revl --santa`          | Have the little Santa visit right away                 |
| `revl --calm`           | A quieter look (`--festive` sits in between)           |

"Skipping permission prompts" means `claude --dangerously-skip-permissions`,
`codex --dangerously-bypass-approvals-and-sandbox` and `grok --always-approve`. Use `--safe`, or set
`"yolo": false` in the config, if you want the prompts back.

On the first interactive `revl` launch, choose one of the agents you have installed.
With only one installed, that choice is automatic. Press Enter to keep
the agent’s normal controls or answer **y** to enable YOLO by default.
An explicit agent skips setup. For example, `revl --claude -b` and `revl --claude -y`
are equivalent. The same flags work with `--codex` and `--grok`. None of these
commands changes your saved preferences. Pipes and utility commands never ask questions.

Use these commands to change the defaults.

```
revl --revl-default codex      # run Codex by default
revl --revl-default grok       # run Grok Build by default
revl --revl-default claude     # run Claude Code by default
revl --revl-default safe       # keep permission prompts
revl --revl-default yolo       # skip them
revl --revl-default codex safe # several at once
revl --revl-default holiday diwali # keep a specific theme
revl --revl-default holiday auto   # return to the calendar
revl --revl-default               # show the current defaults
```

This updates the selected fields in the config file. The flags above (`--claude`, `--codex`, `--grok`, `--safe`,
`--yolo`) still override it for a single run.

Anything Revl doesn't recognise is passed to the agent, so `revl --model opus "fix the tests"` works.
Print mode in Claude and Grok (`-p`), pipes and the agent's own subcommands (`mcp`, `exec`, `update`, ...) run the agent
directly with no wrapper.

### Resume the right conversation

On exit, Revl looks for the agent’s final resume command, then an explicit ID you
opened. Without either, it offers a shortcut only if one top-level transcript in
this folder changed during the session. When the match is ambiguous, use
`revl --codex sessions` or `revl --claude sessions` to choose by title.
Grok keeps its own session list, which `revl --grok sessions` shows.

If an older Revl gave you a Codex subagent ID, try `revl --codex --resume <id>`
again. When the local transcript identifies the main session, Revl opens it and
shows its ID. The list skips subagents and keeps independent forks. Session files
are read only.

## Your calendar

The default `auto` mode matches only events happening on the current local date.
On other days, the neutral star theme shows the weekday and date. The calendar updates
at local midnight, even in an open session. Use `--holiday next` for the next countdown.

Run `revl --today` to see all matching events. You can check any date without
changing your clock or saved settings.

```sh
revl --today=2027-12-25
revl --preview=2027-03-28
```

Your own dated entries take priority. Among built-in events, a celebration starting today
comes before one already in progress. To select only certain events or decide which wins
on a shared date, set `calendar` to a list of names in priority order.

Run `revl --holidays` to see all available names. A dash in the date column means the
theme has no known upcoming date. A greeting works without a countdown. Add dates for
personal occasions like birthdays and anniversaries.

### Date sources and regions

The calendar runs offline. Windows uses your home region. Other systems use the region
in `LC_ALL`, `LC_TIME` or `LANG`. Set `"region": "GB"`, `"US"` or `"CA"` to override
detection. Regional additions include Bonfire Night and the usual England and Wales
[bank holiday dates](https://www.gov.uk/bank-holidays), US Independence Day and Thanksgiving,
and Canada Day and Canadian Thanksgiving. Boxing Day appears in GB, CA, AU, IE and NZ.
These are celebrations on civil dates. The calendar does not track every local closure,
substitute weekday or one-off public holiday. Any theme can be selected in any region.

- [Western Easter](https://aa.usno.navy.mil/faq/easter) and holidays defined by weekdays
  are calculated each year.
- Lunar New Year and Mid-Autumn dates cover 2025–2050 using the
  [Hong Kong Observatory calendar](https://www.hko.gov.hk/en/gts/time/conversion.htm).
- The 2025–2040 tables use [India's Holi and Diwali dates](https://www.timeanddate.com/holidays/india/2027)
  and the eight daytime dates of [Hanukkah](https://www.hebcal.com/holidays/chanukah-2027).
- Ramadan runs from the first fasting day through the day before Eid al-Fitr.
  Ramadan and both Eids use [UK calendar dates](https://www.timeanddate.com/holidays/uk/2027)
  for 2025–2040. Future dates are provisional. [Local moon sightings](https://www.timeanddate.com/holidays/uk/ramadan-begins)
  can change them. Use `holidays.ramadan.date` and `days` to set the local start and duration,
  and override `holidays.eid.date` or `holidays.eid-al-adha.date` if needed.

After a date table runs out, supply local dates in `holidays`. Past dates are never repeated
as guesses. All events use civil days, including observances that begin at sunset.

```sh
revl --holiday lunar-new-year --preview
revl --holiday "Founders’ Day" --holiday-date 05-06
revl --holiday birthday --greeting "Happy birthday, Sam!" --holiday-date 09-14
revl --holiday celebrate --preview --no-particles
```

Use `--holiday-date` with a selected holiday. New names need a date on the command
line or an entry in `holidays`. Both `--holiday-date` and `--greeting` show the band for
that run. A preview always shows the band and includes a flyby if enabled. Add
`--flyby` to preview one even with `--calm`. Use
`revl --claude --preview=2027-03-28` to see the Easter header, a sample
completed turn and the bunny together. The preview doesn't launch Claude.

### A personal calendar

Edit the file printed by `revl --revl-config`. Merge these keys into any settings you
want to keep. This example adds a three-day event, a list of reunion dates and a
custom greeting for a built-in theme.

```json
{
  "holiday": "auto",
  "calendar": ["garden", "reunion", "halloween", "new-year"],
  "holidays": {
    "garden": {
      "name": "Garden Festival",
      "date": "05-06",
      "days": 3,
      "greeting": "Welcome to the garden",
      "motif": "blossom",
      "colors": ["#FF85AD", "#89E5B8", "#FFDC85", "#BAA0FF"],
      "glyphs": ["·", "✿", "❀"]
    },
    "reunion": {
      "name": "Family Reunion",
      "date": ["2027-08-14", "2028-08-12"],
      "motif": "fireworks"
    },
    "halloween": { "greeting": "Trick or treat!" }
  }
}
```

- Use `MM-DD` for an annual event. February 29 waits for the next leap year.
  Use `YYYY-MM-DD` once or list exact dates in any order. `days` counts the start
  day and can be 1 to 366. Active events can span New Year.
- The key is the name to use with `--holiday`, for example `revl --holiday garden`.
  Use `"holiday": "garden"` to keep it on all year. A pinned theme keeps its greeting
  after a one-off date passes.
- Pick four `#RRGGBB` colours and three single-column glyphs, or omit either to use
  the theme defaults. Holiday names and greetings can contain Unicode.
- Set `band.text` to a template with `{greeting}`, `{holiday}`, `{date}` and
  `{countdown}`. The default `{greeting} · {countdown}` drops the countdown on
  narrow screens and avoids repeating the greeting on the day itself.
- Live edits and changes of local date refresh the wrapper. A malformed edit leaves the
  last valid configuration running. Claude reads its own verbs and tips on launch.

## What you get

Claude keeps its own eyes and feet. A small decoration fits into the free row above
its head, like a New Year crown, Easter ears or an Earth Day sprout. The Codex
logo takes a larger decoration when there's space. Claude's spinner, completion
words and conversation colours follow the theme.

Grok starts in its own `terminal` theme, for that session only. Revl turns its 16 basic colours
into the holiday's palette, hangs lights on the prompt box and puts a hat on the logo. Added and
removed lines stay green and red. If you set `GROK_THEME` yourself, Revl leaves it alone. Grok's
other themes paint over the whole window, so particles and visitors have no room in them.

On WSL, Revl tells Grok it is in Windows Terminal when nothing else identifies the terminal. If
`wl-clipboard` isn't installed, Grok copies through X11 instead of Wayland. Use `Alt+Enter` for a new line.

Every built-in holiday has its own light string. New Year stars sparkle, Hanukkah and
Kwanzaa candles flicker, Valentine hearts beat together and Christmas keeps its
twinkling bulbs. The lights speed up while the agent works. `lights.spacing` sets the
distance between them.

<p>
  <img src="images/new-year.png" width="32%" alt="A gold New Year crown above Claude and a firework in flight">
  <img src="images/easter.png" width="32%" alt="Easter ears and a white rabbit">
  <img src="images/halloween.png" width="32%" alt="Halloween cat ears and a bat">
</p>

Each personal holiday starts with a motif. Built-in holidays can have their own
artwork within that motif. Changing a greeting keeps that artwork. Choosing a
different motif switches to its default effects.

| Motif | Default flyby | Examples of holiday artwork |
| --- | --- | --- |
| `fireworks` | Rocket and bursts | Birthday cake, Pride rainbow, New Year’s Eve clock |
| `hearts` | Winged letter | Anniversary hearts |
| `blossom` | Butterfly | Holi powders, Easter bunny, Earth Day globe, shamrock |
| `harvest` | Turning leaf | Thanksgiving pumpkin, Canada Day maple leaf, Kwanzaa kinara |
| `spooky` | Bat | Halloween cat ears |
| `lanterns` | Floating lanterns | Diwali diya, Ramadan crescent, Mid-Autumn moon rabbit |
| `stars` | Shooting star | Eid lantern, Hanukkah menorah, Boxing Day parcel |
| `christmas` | Sleigh and reindeer | Santa hats and snowdrifts |

Each built-in holiday has its own visitor, such as a New Year rooster, a Ramadan camel
or a Bonfire Night hedgehog. Personal holidays get a cat. At Christmas, Santa
visits and snow gathers on prompt borders. The original `--sleigh` and `--santa`
shortcuts select Christmas unless you explicitly pass another `--holiday`.

Particles and visitors use empty cells above the prompt. Lights follow continuous
horizontal rules spanning at least 90% of the terminal and 20 columns. Table joints,
column gaps and inline text keep their formatting. The Codex startup logo stays
as a tinted backdrop after it clears. Use `--no-logo` to disable logo styling.
The `--max` preset enables the greeting by default. Use `--band` with other presets.

### Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+Alt+S` | Toggle particles |
| `Ctrl+Alt+L` | Toggle lights |
| `Ctrl+Alt+P` | Cycle through calm, festive and max |
| `Ctrl+Alt+R` | Call the flyby |
| `Ctrl+Alt+V` | Call the visitor |

## Config

Edit `~/.revl/config.json` to change the display while Revl is running. Unknown top-level keys are ignored and recorded when logging is enabled.

```json
{
  "preset": "max",
  "scrollback": 200,
  "agent": "claude",
  "yolo": false,
  "snow": { "enabled": true, "density": 0.011, "wind": 1 },
  "lights": { "enabled": true, "spacing": 7 },
  "claude": { "bin": null, "settings": {} },
  "codex": { "bin": null, "logo": true },
  "grok": { "bin": null, "logo": true, "theme": true }
}
```

The `snow` section controls all particle styles. `--no-particles` and `--no-snow` are aliases.
Use `snow.glyphs.far`, `mid` and `near` to override individual glyphs across themes.

`claude.settings` is merged over the holiday settings Revl hands to Claude, for example
`{ "editorMode": "vim" }`. `REVL_CLAUDE_BIN`, `REVL_CODEX_BIN` and `REVL_GROK_BIN` override which binary is run.
Set `grok.theme` to `false` to keep Grok's own theme from the next launch.
`revl --revl-config` prints the file path.

Claude Code joins spinner lists from all of its settings files. If you have `spinnerVerbs` or
`spinnerTipsOverride` in `~/.claude/settings.json`, those lines appear alongside the holiday's.
Remove them there to see only the holiday. `revl --revl-doctor` tells you if this applies.

### Coming from xmas

The first run copies `~/.xmas/config.json` to `~/.revl` and leaves the original alone. The old
`--xmas-*` flags and `XMAS_*` variables still work. When both names are set, `REVL_*` wins.

Run `xmas --xmas-update` to move an existing install to Revl. The `xmas` command keeps working.
The next session started with it adds `revl` to the same folder, and later updates keep both current.

## Diagnostics

- `revl --revl-help` prints wrapper options. `revl --claude --help` prints the agent’s help.
- `revl --revl-doctor` checks the PTY, agents, configuration and holiday settings. It reports Claude or Codex as missing even if you only use the other one. Grok is listed when it is installed or your default.
- `--revl-log` writes diagnostics to the Revl home directory. Use `--revl-log=path` or `REVL_LOG` to choose another file.
- `--revl-plain` mirrors the child without the animated overlay. `--revl-no-settings` skips the Claude settings and Grok theme.
- `REVL_HOME`, `CLAUDE_CONFIG_DIR`, `CODEX_HOME` and `GROK_HOME` select the respective configuration directories.

## Updates

Run `revl --update` to compare installed and latest versions immediately. This command
does not launch an agent or install anything. The [PhoenixxLabs feed](https://cdn.phoenixxlabs.com/revl/latest.json)
mirrors stable GitHub releases every minute. If the feed is unavailable, Revl
checks GitHub directly. Interactive sessions check for Revl and agent updates once a day.
Set `"updateCheck": false` or `REVL_NO_UPDATE_CHECK=1` to disable background checks.

Run `revl --revl-update` to install the latest stable version directly in your terminal.
Revl verifies the archive size, SHA-256 digest and executable version, then replaces
the copy you launched. Its directory must be writable. Existing sessions keep running.
Your settings stay in place. Releases before 0.4.1 need a one-time upgrade via
[Releases](https://github.com/phoenixxlabs/revl/releases/latest) or Cargo.

Use `revl --revl-update-agents` to check each installed agent separately. Agent updates
require confirmation. A decline lasts until the next version. Automatic Codex installation is only available for recognised npm installations. Grok checks and installs its own updates.

## Scrollback

Use the mouse wheel to move three lines at a time through normal terminal output.
The default `"scrollback": 200` keeps up to 200 lines. Use `0` to disable local history,
or `2000` to request the previous depth. Values are clamped to 0–10,000. Above 200 columns,
fewer rows are kept to limit memory. The overall ceiling is one million history cells.
Type to return to the live prompt. The greeting stays
in place while you scroll. On narrow screens the countdown disappears first.

Applications that request mouse input or use the alternate screen handle their
own scrolling. In terminals with mouse reporting, hold Shift while dragging
to select text if your terminal supports that shortcut.

## Terminal support

Use a UTF-8 terminal with true colour and a monospace font that covers block, braille and
box-drawing characters. Windows uses ConPTY. Linux and macOS use native pseudo-terminals. Kitty graphics and
keyboard extensions are outside the wrapper’s terminal protocol. Ctrl+click opens web links
and existing paths. If the terminal reserves a hotkey, change its binding in `hotkeys`.
