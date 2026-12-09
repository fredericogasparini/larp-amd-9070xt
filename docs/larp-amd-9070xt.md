# larp-amd-9070xt: changes, settings and credits

`larp-amd-9070xt` is a personal fork of [LarpCity](https://github.com/larpcity/larp) tuned for an
**AMD Radeon RX 9070 XT** (RDNA 4, 16 GB). It is LarpCity's AMD release line plus a set of open
pull requests and fixes that were tested together on that card. Everything here is GPL-3.0-or-later,
like LarpCity, and every change keeps its original author in the git history.

**This fork contains no game files, code or assets.** You need your own copy of the game.

- [Base](#base)
- [What this fork adds](#what-this-fork-adds)
- [Settings used on the RX 9070 XT](#settings-used-on-the-rx-9070-xt)
- [New and changed environment variables](#new-and-changed-environment-variables)
- [Building](#building)
- [Installing over a LarpCity folder](#installing-over-a-larpcity-folder)
- [Going back](#going-back)
- [Known limits](#known-limits)
- [Credits](#credits)
- [Contributing](#contributing)

## Base

| | |
|---|---|
| Upstream | [`larpcity/larp`](https://github.com/larpcity/larp), branch [`release/amd-v1.3.1`](https://github.com/larpcity/larp/tree/release/amd-v1.3.1) at `064df784` (the `v1.3.1` AMD release candidate) |
| Build label | `v1.3.1-amd+rx9070xt-perf-fsrproxy-barriers-ahead-haptics-mainsync-prio-local` (set with `LARP_BUILD` when building) |
| Also from upstream `main` | 21 fixes merged there after the v1.3.1 branch was cut (see [Fixes from LarpCity main](#fixes-from-larpcity-main)) |
| Game build | Retail 1.0.2.1 for the build-specific hooks (weather fix, vignette, first-person view). Everything else does not depend on the game build. |
| Tested on | RX 9070 XT 16 GB, Ryzen 7 9700X, 32 GB RAM, Windows 11, 1080p output, FSR native AA + FSR frame generation 2x, DualSense over USB |

Upstream v1.3.1 already brings, among others: the shared alias pool's heap kept at the render
targets' priority (#4650), pipeline workers that no longer compile the same new shader twice (#4434),
F10 switches for vignette, film grain, lens flares, HDR and motion blur, FOV settings, the opt-in
weather fix, and typed buffer format checks. See the upstream release notes for the full list.

## What this fork adds

Each row is an upstream pull request (open unless marked otherwise) or a fork commit, applied on top
of `release/amd-v1.3.1`. Where it needed changes to fit this line, the last column says so.

### GPU: stability and correctness

| Change | Source | Author | What it does | Notes |
|---|---|---|---|---|
| Depth twins and owned textures kept alive on the host list | [#4011](https://github.com/larpcity/larp/pull/4011) | mynzjerko | Fixes the device removed when switching the upscaler mode in F10 with FSR frame generation on (#3724). | Clean |
| GPU-owned constants skipped in diagnostic notes, alias pools covered | [#4428](https://github.com/larpcity/larp/pull/4428) | Altroo | Diagnostic command notes no longer read GPU-owned constants (#3064, #4394). | Clean |
| `COPY_SOURCE` barriers around texture readback | [#2259](https://github.com/larpcity/larp/pull/2259) | Juliano Laranjeira | Fixes black in-game phone photos on AMD cards (enhanced barriers and exact subresource layouts in `copy_into_block`). | Clean, 5 commits |
| Sparse tiles mapped behind earlier copies | [iceboerg00/larp-amd](https://github.com/iceboerg00/larp-amd) (`be97eb58`, issue 698) | iceboerg00 | The graphics queue waits for the copies already sent before it maps or unmaps tiles of the pieces' buffers. | Clean |
| Targeted per-resource barriers | [#3569](https://github.com/larpcity/larp/pull/3569) | Ming | Replaces global UAV and copy barriers with barriers on the resources involved, so the GPU waits less between passes. | Clean |

### GPU: performance

| Change | Source | Author | What it does | Notes |
|---|---|---|---|---|
| Ray-tracing counts buffer in VRAM | [#2335](https://github.com/larpcity/larp/pull/2335) | SteamEngineAmur | Allocates the RT counts buffer in `DEFAULT` heap memory outside diagnostics builds (about 11% less GPU time in the author's test). | Clean |
| Pipeline wait budget and cold-pipeline drop window | [#4413](https://github.com/larpcity/larp/pull/4413), commits 1 to 3 | LUIS LARIOS | A draw waits at most 10 ms per frame for a pipeline that is not ready; a pipeline still compiling is skipped for 3 frames or 150 ms instead of stalling the frame. | Commits 4 to 7 not taken (they conflict with the worker refactor already in v1.3.x); test names adjusted |
| Upload memory made ahead, copies placed | [#3662](https://github.com/larpcity/larp/pull/3662) (completes [#2578](https://github.com/larpcity/larp/pull/2578) by Luislariosss) | Daniel Liu | Upload arenas and 128 MiB upload heaps are made ahead, one at a time, on a `larp-gpu-ahead` thread; emptied upload heaps are kept (at most 6, above a RAM floor); small buffer-object copies are placed in 16 MiB heaps made ahead. Removes most long frames caused by heap creation on the game's critical path. | Rewritten onto the `Free` free-list type of #4363 (v1.3.1); copy placement falls back to the AMD line's packed copies (`copyheaps`) before committing; `LARP_OWNED_SLAB` kept |

`#3662` replaces [#3571](https://github.com/larpcity/larp/pull/3571) (Ming), which this fork carried
before: both target the same upload-heap churn, and in the A/B posted on #3571 #3662 had fewer
frames over 100 ms (15 to 18 against 25 to 30) and a shorter longest frame (about 185 ms against 258 ms).
The #3571 commit and its revert are both kept in the history.

### Replacement shaders

| Change | Source | Author | What it does |
|---|---|---|---|
| Clustered deferred lighting pixel shaders (`1cd9bc63`, `78a7a69c`) | [#2890](https://github.com/larpcity/larp/pull/2890) | Bud-Open | Hand-written dual-heap HLSL replacements, about 24% faster on one of the passes, with soft bilateral depth weights in the 12-tap sun shadow fill (no Low-GI foliage shimmer). |
| Compute pass `0184869d6e47e5fa` | [#3511](https://github.com/larpcity/larp/pull/3511) | Bud-Open | Wave-agnostic dual-heap HLSL replacement. |
| Radix sort `b1317a69b11072be` | [#1965](https://github.com/larpcity/larp/pull/1965) | Bud-Open | Wave-agnostic TGSM radix sort, with the `group == 0` guard. |
| NaN and division-by-zero guards, cube-array light cookies in 11 replacements | [Androtim/MiniXS](https://github.com/Androtim/MiniXS) (GPL-3.0-or-later) | Androtim, ported by Fred | Removes black or flashing pixels from invalid math in 11 existing replacement shaders (`shaders/replace/`), and samples light cookies as `TextureCubeArray`. |

### Frame generation

| Change | Source | Author | What it does | Notes |
|---|---|---|---|---|
| AMD FidelityFX DX12 proxy swap chain for FSR frame generation | [#3624](https://github.com/larpcity/larp/pull/3624) | LeoooChen | FSR 2x frame generation presents through AMD's own proxy swap chain, which paces the generated frames (on with `LARP_FSR_PROXY=1`). | Fork fix: drops a duplicate `OverrideVersion` left on the AMD line |
| FSR frame generation version choice | fork | Fred | AMD's swap chain takes FSR 3.1 by default; `LARP_FSR_FG_VERSION` (or `fsr_fg_version` in `options.ini`) asks for another offered version, such as `4.0`. | |

### CPU scheduling

| Change | Source | Author | What it does |
|---|---|---|---|
| Title thread priorities capped at above normal | [Androtim/MiniXS #501](https://github.com/Androtim/MiniXS/pull/501), also in [ByBogdy/victory-bogdy](https://github.com/ByBogdy/victory-bogdy) V1.6 | Androtim (idea), ported by Fred | The game's `SetThreadPriority` goes through the kernel module: a thread asked at highest gets above normal (`LARP_TITLE_PRIORITY_MAX`, default `1`), time critical passes as asked. Threads at highest crowd out the ones the game waits for, which shows as long frames; victory-bogdy measured 2% of frames over 50 ms against 13 to 28% without it, on a 6-core CPU. `LARP_TITLE_PRIORITY_MAX=off` passes every priority on as asked. |

### Fixes from LarpCity main

Merged on LarpCity's `main` after the v1.3.1 branch was cut, picked into this fork.

| Change | Source | Author |
|---|---|---|
| Title fence spin replaced with `WaitOnAddress` (less CPU while the game waits for the GPU; `LARP_OPT_FENCE_WAIT=0` turns it off) | [#4477](https://github.com/larpcity/larp/pull/4477) | ExzoTikStyle |
| `heap_buffers` published spans cached, unchanged slots skipped | [#4178](https://github.com/larpcity/larp/pull/4178) | ExzoTikStyle |
| Stale heap span snapshot released on invalidation | [#4726](https://github.com/larpcity/larp/pull/4726) | Youness El Alami |
| f16 interpolation destination and modifiers honoured (visual accuracy; rebuilds the shader cache once) | [#4584](https://github.com/larpcity/larp/pull/4584) | Dr.Jumbled |
| VALU scalar destination codes of 128 and up refused instead of a panic (rebuilds the shader cache once) | [#4293](https://github.com/larpcity/larp/pull/4293) | Pavan Rikhi |
| DirectStorage: realtime request priority kept | [#4014](https://github.com/larpcity/larp/pull/4014) | vanya890 |
| DirectStorage: store queue drained and writes disabled on a failed open | [#3292](https://github.com/larpcity/larp/pull/3292) | Logan |
| DirectStorage: common source errors explained | [#4668](https://github.com/larpcity/larp/pull/4668) | vanya890 |
| System dialog: null `GWLP_USERDATA` and negative text length guarded (crash) | [#3307](https://github.com/larpcity/larp/pull/3307) | Logan |
| XMA audio: a voice's overlap carried to its next context at full precision | [#4912](https://github.com/larpcity/larp/pull/4912) | s3lverd |
| Audio: no output warnings during shutdown | [#4447](https://github.com/larpcity/larp/pull/4447) | Youness El Alami |
| Loader: cached next-page answer forgotten after 4096 uses | [#4362](https://github.com/larpcity/larp/pull/4362) | s3lverd |
| Pipelines: D3D12 modules identified by content in the warm manifest | [#3062](https://github.com/larpcity/larp/pull/3062) | RedactedMule |
| Pipelines: warm manifest kept when a stall, stack-dump or watchdog switch is set | [#3772](https://github.com/larpcity/larp/pull/3772) | Pablo |
| Haptics: `LARP_HAPTICS_GAIN_DB` clamped at start like the F10 row (-24 to +24 dB) | [#3658](https://github.com/larpcity/larp/pull/3658) | BeegSchmooze |
| `zip-logs` takes `controls.ini` from the `settings.ini` folder too | [#3593](https://github.com/larpcity/larp/pull/3593) | BeegSchmooze |
| `larp config` shows the game's save paths | [#4221](https://github.com/larpcity/larp/pull/4221) | vanya890 |
| Startup timings reported from `play.log` | [#4897](https://github.com/larpcity/larp/pull/4897) | Kassadd |
| Frame reports: late recording and submission, copy traffic and VRAM budget, cheaper interval sorting | [#1061](https://github.com/larpcity/larp/pull/1061), [#1078](https://github.com/larpcity/larp/pull/1078), [#3978](https://github.com/larpcity/larp/pull/3978) | biega-dev, vanya890 |

Not taken from `main`: the shader optimiser passes #3758 and #3883 (they conflict with the AMD line's
fixes for an `amdxc64` driver crash), and CI and documentation-only commits. #4420, #4434 and #4313
are already in v1.3.1.

### DualSense haptics

| Change | Source | Author | What it does | Notes |
|---|---|---|---|---|
| USB audio haptics kept on, rumble fused into it | [#1909](https://github.com/larpcity/larp/pull/1909) (fixes #1525) | scratchyone | HID output reports no longer set the compatible-vibration flags while USB haptics stream (those flags switch the actuators to legacy rumble and silence channels 3 and 4). Xbox rumble is mixed into the haptics stream (`LARP_HAPTICS_RUMBLE_MIX`), fallback rumble uses the DualSense's v2 rumble, and a W^X trampoline fix. | Merged by hand into the v1.3.x `playstation.rs` and `haptics.rs` |
| HID rumble back when haptics is switched off in F10 | fork | Fred | With haptics turned off live in F10, the pad rumbles again through HID instead of staying silent. | |

The real PS5-style haptics need the DualSense on **USB** and its Windows audio endpoint
**Speakers (DualSense Wireless Controller)** enabled (Sound settings, or Device Manager). The log says
`haptics: playing PadHaptics ... on DualSense channels 3 and 4` when it works, and
`no 4-channel DualSense audio endpoint` when Windows has that endpoint disabled.

## Settings used on the RX 9070 XT

These are the values this fork was tested with. They are starting points, not requirements.

`settings.ini` (`data\7952987A\settings.ini`, or F10):

```ini
[picture]
resolution = 1920x1080
upscaler = fsr
upscaler_mode = native          ; FSR as anti-aliasing; the card is the limit, not the render size
upscaler_sharpening = 0.7
frame_generation = 2x
frame_generator = fsr
antilag2 = on                   ; off by itself while frame generation runs
motion_blur = off
vignette = off
weather_fix = on                ; game build 1.0.2.1 only, takes effect at the next start
```

`options.ini`: `frame_rate=60`, `fsr_fg_version=4.0` (use `3.1` if FSR 4 frame generation gives a
device removed on your driver).

`bin\launch.ps1`, after the other `$env:` lines:

```powershell
$env:LARP_FSR_PROXY = '1'             # AMD proxy swap chain for FSR frame generation (#3624)
$env:LARP_HAPTICS_RUMBLE_MIX = '0'    # PS5 haptics only, no Xbox rumble mixed in (#1909)
$env:LARP_HAPTICS_GAIN_DB = '14'      # the gain the game uses on PC with a DualSense
```

Display: with frame generation on, a FreeSync range that covers the generated rate (for example 100 Hz
on a 62 to 119 Hz HDMI FreeSync monitor) gives the smoothest result.

## New and changed environment variables

| Variable | Values | Default | From |
|---|---|---|---|
| `LARP_FSR_PROXY` | `1` | off | #3624 |
| `LARP_FSR_FG_VERSION` | an offered FSR version, e.g. `3.1`, `4.0` | `3.1` | fork |
| `LARP_PIPELINE_WAIT_MS` | `<ms>`, `0` = off | `10` | #4413 |
| `LARP_PIPELINE_DROP_FRAMES` | `<n>` | `3` | #4413 |
| `LARP_PIPELINE_DROP_MS` | `<ms>`, `0` = off | `150` | #4413 |
| `LARP_UPLOAD_AHEAD` | `0`/`off` to disable | on | #3662 |
| `LARP_UPLOAD_SINGLEFLIGHT` | `0`/`off` to disable | on | #3662 |
| `LARP_COPIES_PLACED` | `0`/`off` to disable | on | #3662 |
| `LARP_TITLE_PRIORITY_MAX` | `-2` to `2`, `off` | `1` (above normal) | fork (MiniXS #501) |
| `LARP_OPT_FENCE_WAIT` | `0` to disable | on | #4477 |
| `LARP_HAPTICS_RUMBLE_MIX` | `0` to `1` | `0.65` | #1909 |
| `LARP_DS_RUMBLE_V1` | `1` | off (v2 rumble) | #1909 |

The full list, upstream's included, is in [environment-variables.md](environment-variables.md).

## Building

Requirements are upstream's (Rust toolchain from `rust-toolchain.toml`, MSVC build tools, and the
Windows SDK's `dxc.exe` for the replacement shaders). The repository path gets long inside `target\`,
so build from a short drive letter:

```powershell
subst L: C:\path\to\larp-amd-9070xt
cd L:\
$env:LARP_BUILD = 'v1.3.1-amd+rx9070xt-perf-fsrproxy-barriers-ahead-haptics-mainsync-prio-local'
cargo build --release -p larp
cargo test --release -p larp-hle -p larp-game -p larp-gpu --lib
cd C:\
subst L: /D
```

The program is `target\release\larp.exe`. The build also compiles the replacement shaders
(`shaders/replace/`) with `dxc` into `target\shader-replace\` (and its `heap-2097152\` folder).

## Installing over a LarpCity folder

1. Start from a working LarpCity **AMD** `Larp\` folder (the `-amd` FULL package of the matching
   upstream release), with `configure.cmd` already run.
2. Close the game, keep a copy of `bin\larp.exe`, and copy the fork's `larp.exe` over it.
3. Copy the contents of `target\shader-replace\` over `bin\shader-replace\` (keep a copy of the old
   folder). The shaders are loaded from disk at start and checked; a bad file is refused, not used.
4. Start the game and wait for the shader counter to reach 100% (the first start rebuilds the shader cache,
   because of #4584 and #4293). The log (`logs\play.log`) shows the `larp build v1.3.1-amd+rx9070xt...` line.

## Going back

Copy the `larp.exe` you kept over `bin\larp.exe`. Settings and saves are not changed by this fork's exe;
the shader cache it rebuilt is rebuilt again once by the older exe.

## Known limits

- The view heap is capped at 1,000,000 descriptors; the game asks for 1,245,184, so slots past
  606,782 read null (`LARP_VIEW_HEAP=uncapped` uses the 2,097,152 variants; not yet A/B tested here).
- The weather fix, vignette switch and first-person view hook only game build 1.0.2.1.
- #1909, #3569, #3624, #3662 and the other pull requests above are still under review upstream and may
  change or be declined there.

## Credits

This fork only collects and adapts other people's work. Thanks to:

- **LarpCity** maintainers and contributors ([larpcity/larp](https://github.com/larpcity/larp)), and
  through it VIctory ([Marvisak/VIctory](https://github.com/Marvisak/VIctory)) and CNF's original `larp`.
- **mynzjerko** (#4011), **Altroo** (#4428), **Juliano Laranjeira** (#2259), **SteamEngineAmur** (#2335),
  **Bud-Open** (#2890, #3511, #1965), **LUIS LARIOS** (#4413), **Daniel Liu** (#3662) and
  **Luislariosss** (#2578), **Ming** (#3569, and #3571 before it), **LeoooChen** (#3624),
  **scratchyone** (#1909).
- From LarpCity `main`: **ExzoTikStyle** (#4477, #4178), **Youness El Alami** (#4726, #4447), **Dr.Jumbled**
  (#4584), **Pavan Rikhi** (#4293), **vanya890** (#4014, #4668, #4221, #3978), **Logan** (#3292, #3307),
  **s3lverd** (#4912, #4362), **RedactedMule** (#3062), **Pablo** (#3772), **BeegSchmooze** (#3658, #3593),
  **Kassadd** (#4897), **biega-dev** (#1061, #1078).
- **iceboerg00** ([iceboerg00/larp-amd](https://github.com/iceboerg00/larp-amd)) for the sparse tiles fix.
- **Androtim** ([Androtim/MiniXS](https://github.com/Androtim/MiniXS)) for the shader guards and the title thread priority cap (#501).
- **ByBogdy** ([ByBogdy/victory-bogdy](https://github.com/ByBogdy/victory-bogdy)), whose release notes
  pointed to #3569 and #3571 and whose V1.6 measured the thread priority cap.
- Fork maintenance, conflict resolution and testing: **Fred**, with Claude Code.

## Contributing

- Bugs that also happen on upstream LarpCity belong to
  [larpcity/larp issues](https://github.com/larpcity/larp/issues) (with `larp zip-logs`), and fixes
  are best sent there as pull requests, so every LarpCity user gets them.
- Issues in this fork are for what only happens with this build: say the build label from the log,
  your card and driver, and attach `logs\play.log`.
- When a pull request carried here is merged upstream, the fork moves to the upstream commit and drops
  its own copy.
