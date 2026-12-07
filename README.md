# nomac

nomac is a command-line and MCP layer. It lets coding agents build, run and test iOS apps on Linux, using the x86Sim engine.

**Credit first.** nomac uses [x86Sim](https://github.com/x86sim/x86sim). We did not write the simulator. x86Sim does the hard work: it runs Apple's iOS simulator runtime on Linux. nomac is a small wrapper that gives an agent short commands, JSON output and fixed exit codes.

**Status: quiet release 0.3. Tested with x86Sim 0.12.0.** It also works with 0.11.0 and 0.8.x. It is early software. It was tested on one machine (see "Measured results").

## What works and what does not yet

| Works | Does not work yet |
|---|---|
| Start a phone, launch an app, tap, type, scroll | No camera |
| Read the screen as a short list of elements | No microphone by default |
| Assert text on screen, take a screenshot | Google ML Kit needs x86Sim 0.12.0 or newer (`build` links it by default there; `--mlkit exclude` leaves it out) |
| Build an Expo, React Native or SwiftUI app for the simulator | Slow: the CPU draws the screen |
| Run a flow file and write a JUnit report | One phone at a time on 15 GiB of RAM |
| Serve the same actions as an MCP server | You must download Apple's runtime and SDK yourself |

## Requirements

- A Linux x86-64 machine. nomac was tested on Fedora 44. Check the x86Sim page for its exact needs.
- x86Sim 0.12.0, installed by you. nomac also works with 0.11.0 and 0.8.x.
- About 15 GiB of RAM and about 50 GB of free disk. The iOS runtime is large.
- Apple's iOS simulator runtime and the Xcode SDK. You download them from Apple. nomac does not ship them. Read the legal note below first.
- Rust, only if you build from source. A Linux binary is on the [releases page](https://github.com/consultantstanleymn/nomac-ios-sim/releases), and `cargo install nomac` also works.

## Quick start

1. Install x86Sim 0.12.0 from its [releases page](https://github.com/x86sim/x86sim/releases). Follow its own instructions. We suggest you run it as a separate sandbox user. Script: [scripts/00-create-sandbox-user.sh](scripts/00-create-sandbox-user.sh).
2. Run `x86sim check`. If it fails with "Apple's simulator parts", run `x86sim dev setup sdk --xip PATH_TO_Xcode.xip`. You download that .xip from Apple.
3. Create a phone named `work` with x86Sim (see its docs).
4. Install nomac: `cargo install nomac`, or download the binary from the releases page, or build it with `cd nomac && cargo build --release`.
5. Run `nomac doctor`. It prints the x86Sim version, the runtime build, the SDK and the next fix.
6. Run `nomac up`, then `nomac run com.example.App`, then `nomac look`.

Settings come from environment variables: `NOMAC_USER` (default `iossim`, use `-` for none), `NOMAC_X86SIM_DIR`, `NOMAC_PHONE` (default `work`), `NOMAC_DENY`. More detail: [nomac/README.md](nomac/README.md). Errors: [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md).

## Use with your agent

nomac runs as an MCP server on stdio: `nomac mcp`. It offers 9 tools: status, run, look, do, expect, shot, settle, sdk, device. These agent clients can start it:

Claude Code:

```
claude mcp add nomac -- nomac mcp
```

Cursor (`.cursor/mcp.json`) and Gemini CLI (`~/.gemini/settings.json`) use the same JSON:

```json
{ "mcpServers": { "nomac": { "command": "nomac", "args": ["mcp"] } } }
```

Codex (`~/.codex/config.toml`):

```toml
[mcp_servers.nomac]
command = "nomac"
args = ["mcp"]
```

The agent can also call the CLI directly. Agent instructions: [AGENTS.md](AGENTS.md), [skills/nomac/SKILL.md](skills/nomac/SKILL.md), [llms.txt](llms.txt).

## CLI verbs

Every command prints one JSON object: `{"ok":true,"data":{...},"ms":330}`. Add `--text` for a short human form.

| Verb | What it does |
|---|---|
| `up`, `down` | Start or stop the phone. `up` refuses when memory is short. |
| `status` | Load, memory, device state, app in front. |
| `doctor` | Check the setup and print the next fix. |
| `settle` | Wait until the machine is quiet. |
| `run TARGET` | Install (a `.app` path), launch, bring to front, wait until ready. |
| `look` | Compact screen: elements, `rev`, `changed`. |
| `do VERB ARGS` | Verbs: tap, long-press, type, fill, drag, scroll, scroll-to, swipe, set-value, key, press, open, app, home, lock, openurl, terminate. Flags: `--verify`, `--unsafe`, `--timeout S`. |
| `expect TARGET` | Assert on screen. Exit 1 when false. |
| `shot [OUT.png]` | Screenshot. Blocked when a name on your deny list is in the accessibility text (not the pixels). |
| `build DIR` | Patch a throwaway copy, build for the simulator, check the SDK. Flags: `--entitlements F`, `--mlkit link|exclude` (Google ML Kit: linked by default on x86Sim 0.12.0 or newer, excluded on older versions), `--timeout S`. `build --patches` lists the patches. |
| `device ACTION` | Deep link, location, permissions, appearance, locale, keychain reset. |
| `test FLOW` | Run a flow file. Optional `--junit OUT.xml`. |
| `mcp` | MCP server on stdio. |
| `sdk PATH` | Show the SDK recorded in a built app. |
| `x86sim ARGS` | Pass through to x86Sim. Refuses `screenshot` and `recordVideo` (use `shot`). |

Exit codes: 0 ok, 1 assertion or action failed, 2 usage, 3 device busy, 4 timeout, 5 setup problem.

## How it works

```
your agent -> nomac -> x86Sim -> iOS simulator runtime -> your app
 (CLI or MCP)  (JSON,   (Linux host:       (Apple files
               exit      Darling, CPU       you download)
               codes)    translation,
                         Metal to Vulkan)
```

nomac runs `x86sim` as a separate program. It sends arguments and reads JSON. It contains no x86Sim code.

## Measured results

Numbers come from one host: a MacBook Pro mid 2015, i7-4770HQ, 15 GiB RAM, CPU drawing. Load was high during some runs. Most values are single runs. Your results will differ.

| Item | x86Sim 0.8.1 (2026-12-02/03) | x86Sim 0.11.0 with AOT image (2026-12-06) |
|---|---|---|
| Boot to home screen | 268 s | 87 s |
| Phone memory at boot | 4 to 5 GB | 3.34 GB (5.9 GB after 75 minutes of builds and flows, peak 10.4 GB) |
| Tap plus screenshot | 7 s | median 0.72 s (3 runs) |

The 0.11.0 time to tap and screenshot includes the start of the CLI. Saved states restore a disk state, not RAM, so a restore is not faster than a boot. Source and full tables: [docs/RESULTS.md](docs/RESULTS.md), table "x86Sim 0.8.1 versus 0.11.0", the flow results and the 0.12.0 retest (boot 82 s on a busy host, ML Kit barcode and text recognition ran, relaunch after a locale change median 21 s).

## Legal note

nomac does not include any Apple software. You download Apple's files yourself. You are responsible for Apple's terms, including the Xcode and Apple SDKs Agreement. That agreement says Apple's software is authorised for execution only on an Apple-branded product running macOS. Running it on Linux is a conflict with that wording. This project does not claim that your use is allowed. nomac is not affiliated with, endorsed by, or sponsored by Apple. This text is not legal advice. Read [docs/LEGAL.md](docs/LEGAL.md) and get legal advice if you are unsure.

iOS, iPhone and Xcode are trademarks of Apple Inc. They appear here only to describe compatibility.

## Credits

nomac stands on the work of others: x86Sim and its contributors, Darling, dynarmic, metal2vulkan, Mesa lavapipe, rcodesign (apple-platform-rs), xtool, ipsw, the Swift toolchain, CocoaPods and Expo. Details and licences: [NOTICE](NOTICE) and [docs/LICENSES.md](docs/LICENSES.md).

## More

- [docs/WRITEUP.md](docs/WRITEUP.md): the manual build story, facts table and failure lookup (written for x86Sim 0.8.1).
- [docs/PATCHES.md](docs/PATCHES.md): the patches this project applies.
- [examples/](examples/): sample apps.
- [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md).
- Blog post: https://stanley-n.com/ios-on-linux/

## License

MIT. Copyright (c) 2026 Stanley Sujith Nelavala. See [LICENSE](LICENSE). x86Sim and other parts keep their own licences.
