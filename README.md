<p align="center">
  <a href="https://phoenixxlabs.com"><img src="docs/images/phoenixxlabs.png" width="76" height="76" alt="PhoenixxLabs"></a>
</p>

<h1 align="center">Revl</h1>

<p align="center">Animated holidays for Claude Code, Codex and Grok, all year round.</p>

<p align="center">
  <strong><a href="https://github.com/phoenixxlabs/revl/releases/latest/download/revl-setup.exe">Download Revl Setup for Windows x64</a></strong>
</p>

<p align="center">
  <a href="https://github.com/phoenixxlabs/revl/releases/latest">Portable ZIP and checksums</a> ·
  <a href="docs/GUIDE.md">User guide</a> ·
  <a href="CHANGELOG.md">What’s new</a> ·
  <a href="#coming-from-xmas">Coming from xmas?</a>
</p>

<a id="terminal-previews"></a>
<a id="claude-code"></a>

<p align="center"><strong>Claude Code</strong></p>

<p align="center">
  <img src="docs/images/new-year.png" width="32%" alt="Claude Code at New Year with Claude in a top hat and a rocket in flight">
  <img src="docs/images/holi.png" width="32%" alt="Claude Code at Holi with Claude splashed in colour and bowls of bright powder">
  <img src="docs/images/eid.png" width="32%" alt="Claude Code at Eid with a crescent and lantern">
  <img src="docs/images/easter.png" width="32%" alt="Claude Code at Easter with Claude in bunny ears and a white rabbit">
  <img src="docs/images/halloween.png" width="32%" alt="Claude Code at Halloween with Claude in a witch hat and a bat">
  <img src="docs/images/diwali.png" width="32%" alt="Claude Code at Diwali with Claude in a turban and a lit lamp">
</p>

<a id="codex"></a>

<p align="center"><strong>Codex</strong></p>

<p align="center">
  <a href="docs/images/codex-new-year.png"><img src="docs/images/codex-new-year.png" width="49%" alt="Codex at New Year with a gold crown above the Codex logo"></a>
  <a href="docs/images/codex-holi.png"><img src="docs/images/codex-holi.png" width="49%" alt="Codex at Holi with bowls of bright powder above the Codex logo"></a>
  <a href="docs/images/codex-eid.png"><img src="docs/images/codex-eid.png" width="49%" alt="Codex at Eid with a crescent and lantern above the Codex logo"></a>
  <a href="docs/images/codex-easter.png"><img src="docs/images/codex-easter.png" width="49%" alt="Codex at Easter with a white rabbit above the Codex logo"></a>
  <a href="docs/images/codex-halloween.png"><img src="docs/images/codex-halloween.png" width="49%" alt="Codex at Halloween with a bat above the Codex logo"></a>
  <a href="docs/images/codex-diwali.png"><img src="docs/images/codex-diwali.png" width="49%" alt="Codex at Diwali with a lit lamp above the Codex logo"></a>
</p>

<a id="grok"></a>

<p align="center"><strong>Grok</strong></p>

<p align="center">
  <a href="docs/images/grok-new-year.png"><img src="docs/images/grok-new-year.png" width="49%" alt="Grok at New Year with a party hat on the Grok logo"></a>
  <a href="docs/images/grok-holi.png"><img src="docs/images/grok-holi.png" width="49%" alt="Grok at Holi with the Grok logo splashed in colour"></a>
  <a href="docs/images/grok-eid.png"><img src="docs/images/grok-eid.png" width="49%" alt="Grok at Eid with crescent lights on the prompt box"></a>
  <a href="docs/images/grok-easter.png"><img src="docs/images/grok-easter.png" width="49%" alt="Grok at Easter with bunny ears on the Grok logo"></a>
  <a href="docs/images/grok-halloween.png"><img src="docs/images/grok-halloween.png" width="49%" alt="Grok at Halloween with a witch hat on the Grok logo"></a>
  <a href="docs/images/grok-diwali.png"><img src="docs/images/grok-diwali.png" width="49%" alt="Grok at Diwali with the Grok logo in a turban"></a>
</p>

Revl runs your usual `claude`, `codex` or `grok` and decorates the terminal around it. Every built-in
holiday has its own Claude costume, lights, drifting particles, visitor and phrases.
Codex gets its logo in holiday colours with an ornament on top. Grok loses its grey background
and takes the holiday’s colours throughout, with a hat on its logo.
New Year stars sparkle, Hanukkah candles flicker and a hedgehog turns up on Bonfire Night.

## Choose a celebration

Plain `revl` checks your local date and region. It celebrates holidays on their actual
days and shows the weekday and date between events. Use `--holiday next` for a countdown.
Preview any date without opening an agent.

```sh
revl --holidays
revl --today
revl --preview=2027-10-29
revl --claude --preview=2027-03-28
revl --holiday halloween --flyby
revl --holiday "Launch Day" --holiday-date 09-18 --greeting "Ready for launch"
revl --revl-default holiday christmas
revl --revl-default holiday auto
```

[Create your own calendar](docs/GUIDE.md#your-calendar) with custom colours, glyphs,
greetings, multi-day events and dates that change each year. The calendar works offline.

## Install

| Platform | Download |
| --- | --- |
| Windows x64 | [Setup](https://github.com/phoenixxlabs/revl/releases/latest/download/revl-setup.exe) or [portable ZIP](https://github.com/phoenixxlabs/revl/releases/latest) |
| macOS | [Apple silicon](https://github.com/phoenixxlabs/revl/releases/latest/download/revl-macos-arm64.zip) · [Intel](https://github.com/phoenixxlabs/revl/releases/latest/download/revl-macos-x64.zip) |
| Linux | [x64](https://github.com/phoenixxlabs/revl/releases/latest/download/revl-linux-x64.zip) · [ARM64](https://github.com/phoenixxlabs/revl/releases/latest/download/revl-linux-arm64.zip) |

### Install on Windows

Run [**revl-setup.exe**](https://github.com/phoenixxlabs/revl/releases/latest/download/revl-setup.exe)
and choose **Yes**. Open a new terminal and run

```powershell
revl
```

Setup installs for your account and adds `revl` to your PATH. No administrator rights,
Rust toolchain or Node.js runtime are needed for the wrapper.

### Install on macOS or Linux

Extract the ZIP for your machine, open a terminal in the extracted folder and run
`./revl`. To use it from any directory, install it for your account.

```sh
mkdir -p "$HOME/.local/bin"
install -m 755 revl "$HOME/.local/bin/revl"
export PATH="$HOME/.local/bin:$PATH"
revl
```

If needed, add that `export` line to `~/.zshrc` or `~/.bashrc` for future shells.
Linux builds target glibc 2.35 or newer. macOS downloads are not Apple-notarized.
See the [user guide](docs/GUIDE.md#installation) for checksums and source builds.

### First launch

On first launch, Revl detects Claude Code, Codex and Grok Build. If you have more than one, choose
your default. If only one is installed, Revl selects it automatically. Press Enter
at the YOLO question to keep your agent’s normal controls. Run `revl --setup`
to change either choice later.

> [!WARNING]
> YOLO skips permission prompts and bypasses the Codex sandbox. The shortcuts
> `-b` and `-y` enable it for one session. Use `--safe` to keep the agent’s own
> controls for one session, even if you saved YOLO as your default.

### Coming from xmas

Revl is the new name for xmas. Update from your terminal to move across.

```sh
xmas --xmas-update
```

Your settings are copied over on the first run. The `xmas` command and the old `--xmas-*` flags
keep working, and `revl` is added beside it the next time you start a session.
Versions before 0.4.1 need a fresh [install](#install).

## Christmas

<p align="center">
  <a href="docs/images/codex.png"><img src="docs/images/codex.png" width="960" alt="Codex with snow and a Christmas countdown"></a>
</p>

<a id="sleigh-flyby"></a>

Run `revl --claude --sleigh` or `revl --codex --sleigh` to see the flyby.
Press **Ctrl+Alt+R** during a session to call it again.

<p align="center">
  <a href="docs/images/claude.png"><img src="docs/images/claude.png" width="960" alt="Santa and three reindeer crossing a live Claude Code session"></a>
</p>

## Make it yours

Your agent keeps its usual sign-in, projects and sessions. Run `claude`, `codex` or
`grok` directly whenever you want the original display.

| Command | What it does |
| --- | --- |
| `revl --claude`, `revl --codex` or `revl --grok` | Pick an agent for this session |
| `revl --claude -b` or `revl --codex -y` | Run any agent in YOLO mode once |
| `revl --revl-default` | Show saved choices |
| `revl --revl-default codex safe` | Make Codex the default and keep approval prompts |
| `revl --resume` | Pick a saved session |
| `revl --holidays` | List every holiday and its next date |
| `revl --calm` | Use fewer particles and animations |
| `revl --flyby --visit` | Call the current holiday's flyby and visitor |
| `revl --sleigh --santa` | Call the sleigh and Santa |
| `revl --update` | Check the installed version against the latest stable release |
| `revl --revl-update` | Install the latest stable Revl in place from the terminal |
| `revl --revl-update-agents` | Check each agent separately and prompt before installing |
| `revl --revl-help` | Show all wrapper options |

Press **Ctrl+Alt+P** to cycle through the three intensity levels. Toggle particles with **Ctrl+Alt+S**
and lights with **Ctrl+Alt+L**. The [user guide](docs/GUIDE.md) covers configuration, shortcuts
and the [scrollback memory setting](docs/GUIDE.md#scrollback).

## Licence

**Free for noncommercial use with credit to PhoenixxLabs.** The source is available under
[PolyForm Noncommercial 1.0.0](LICENSE). Anthropic and OpenAI may also use Revl
commercially as a wrapper with credit under the [wrapper exception](COMMERCIAL-LICENSE.md).
No other commercial licence is offered.

[Contributing](CONTRIBUTING.md) · [Architecture](docs/ARCHITECTURE.md) · [Releases](docs/RELEASE.md) · [Security](SECURITY.md)
