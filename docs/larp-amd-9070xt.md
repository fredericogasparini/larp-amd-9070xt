# larp-amd-9070xt: changes, settings and credits

`larp-amd-9070xt` is a personal fork of [LarpCity](https://github.com/larpcity/larp) tuned for an
**AMD Radeon RX 9070 XT** (RDNA 4, 16 GB). It is LarpCity's AMD release line plus a set of open
pull requests and fixes that were tested together on that card. Everything here is GPL-3.0-or-later,
like LarpCity, and every change keeps its original author in the git history.

**This fork contains no game files, code or assets.** You need your own copy of the game.

- [Base](#base)
- [What this fork adds](#what-this-fork-adds)
- [From other projects](#from-other-projects)
- [Open LarpCity pull requests](#open-larpcity-pull-requests)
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
| Upstream | [LarpCity](https://git.larpcity.xyz/larpcity/larp) (moved from GitHub to its own Forgejo; [GitHub mirror](https://github.com/larpcity/larp)), AMD release `v1.3.1` (branch `release/amd-v1.3.1`, `87f90178`): tag `v1.3.1-amd-rc.4` (`2554c234`) plus #3293, #3316, #3327 and #5951 |
| Build label | `v1.3.1-amd-9070xt.3` (set with `LARP_BUILD` when building) |
| On top | This fork's own changes (below), 100 open LarpCity pull requests that apply on the AMD line (see [Open LarpCity pull requests](#open-larpcity-pull-requests)), and a few fixes from other projects (see [From other projects](#from-other-projects)) |
| Game build | Retail 1.0.2.1 for the build-specific hooks (weather fix, vignette, first-person view, camera turn limit). Everything else does not depend on the game build. |
| Tested on | RX 9070 XT 16 GB, Ryzen 7 9700X, 32 GB RAM, Windows 11, 2560x1440 swap chain shown on a 1080p monitor, FSR + FSR frame generation 2x (3.1, then 4.0) through AMD's proxy swap chain, DualSense over USB |

LarpCity's rc.4 already holds what this fork used to carry from LarpCity `main` and the ray-tracing
counts buffer in VRAM, so those are no longer fork changes: #4477, #4178, #4726, #4584, #4293, #4014, #3292, #4668, #3307, #4912, #4447, #4362, #3062, #3772, #3658, #3593, #4221, #4897, #1061, #1078, #3978 and #2335. See the upstream release notes for everything else rc.4 brings.

## What this fork adds

Each row is an upstream pull request (open unless marked otherwise) or a fork commit, applied on top
of LarpCity's AMD `v1.3.1`. Where it needed changes to fit this line, the last column says so.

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
| FSR 3.1 frame generation car fix, screen-edge fade, steady car shadow | [#4130](https://git.larpcity.xyz/larpcity/larp/pulls/4130) (with #3968, #3969) | P2xe1 | At low fps the car keeps its mark between real frames (no smear behind it), no line at the bottom edge, and the car's shadow stays steady. Replaces AMD's frame generation passes with patched ones at context creation. FSR 3.1 only (not 4.0); needs `amd_fidelityfx_framegeneration_dx12.dll` 4.0.2.4555. `LARP_FG_CAR_FIX=0`, `LARP_FG_CAR_SHADOW=0`, `LARP_FG_EDGE_FIX=0` turn the parts off. | Fork: also wired into the proxy swap chain path (#3624). The build downloads 13 FidelityFX SDK v2.4.0 files from AMD's GitHub (pinned commit, BLAKE3-checked) |
| Even frame pacing while FSR generates | [ka1qux/clancy-larp](https://github.com/ka1qux/clancy-larp) `0e56937` | ka1qux | While AMD's frame generation generates, a frame begins at least one interval after the last and is never begun early to catch up. Measured there (RX 7800 XT, 1440p, FSR 2x): the slowest 1% of frames about 60% faster, no fps cost. `LARP_EVEN_PACING=0` never, `1` always. | |
| Camera turn limit taken out | [#3362](https://git.larpcity.xyz/larpcity/larp/pulls/3362) | moistman7 | The title limits how far the camera turns between two frames, which made the motion vectors of fast turns too short for the upscaler and frame generation. Patched out on build 1.0.2.1 (`LARP_TURN_LIMIT=1` keeps it). | |

### CPU scheduling and uploads

| Change | Source | Author | What it does |
|---|---|---|---|
| Direct-write feed for the fed heap | [#1931](https://git.larpcity.xyz/larpcity/larp/pulls/1931) | UlisesVoxer, `inline` mode by Fred (the clancy-larp way) | `LARP_FEED_DIRECT=1`: the fed heap lives in GPU upload memory, written by a feeder thread; `inline`: written on the announcing threads. Off by default (no gain measured on a GPU-bound RX 9070 XT). |
| Title thread priorities capped at above normal | [Androtim/MiniXS #501](https://github.com/Androtim/MiniXS/pull/501), also in [ByBogdy/victory-bogdy](https://github.com/ByBogdy/victory-bogdy) V1.6 | Androtim (idea), ported by Fred | The game's `SetThreadPriority` goes through the kernel module: a thread asked at highest gets above normal (`LARP_TITLE_PRIORITY_MAX`, default `1`), time critical passes as asked. Threads at highest crowd out the ones the game waits for, which shows as long frames; victory-bogdy measured 2% of frames over 50 ms against 13 to 28% without it, on a 6-core CPU. `LARP_TITLE_PRIORITY_MAX=off` passes every priority on as asked. |

### DualSense haptics

| Change | Source | Author | What it does | Notes |
|---|---|---|---|---|
| USB audio haptics kept on, rumble fused into it | [#1909](https://github.com/larpcity/larp/pull/1909) (fixes #1525) | scratchyone | HID output reports no longer set the compatible-vibration flags while USB haptics stream (those flags switch the actuators to legacy rumble and silence channels 3 and 4). Xbox rumble is mixed into the haptics stream (`LARP_HAPTICS_RUMBLE_MIX`), fallback rumble uses the DualSense's v2 rumble, and a W^X trampoline fix. | Merged by hand into the v1.3.x `playstation.rs` and `haptics.rs` |
| HID rumble back when haptics is switched off in F10 | fork | Fred | With haptics turned off live in F10, the pad rumbles again through HID instead of staying silent. | |

The real PS5-style haptics need the DualSense on **USB** and its Windows audio endpoint
**Speakers (DualSense Wireless Controller)** enabled (Sound settings, or Device Manager). The log says
`haptics: playing PadHaptics ... on DualSense channels 3 and 4` when it works, and
`no 4-channel DualSense audio endpoint` when Windows has that endpoint disabled.

## New in v1.3.1-amd-9070xt.3

| Change | Source | Author | What it does |
|---|---|---|---|
| LarpCity AMD `v1.3.1` final | [release/amd-v1.3.1](https://github.com/larpcity/larp/tree/release/amd-v1.3.1) | LarpCity, amazedturnip, Yahiake | The four fixes since rc.4: system language lookup (#3293), long `winmm.dll` path (#3316), `SizeMB` overflow (#3327, already here), frame-generation size warning (#5951). No shader changes. |
| Residency priority gated by the local budget | [#6086](https://github.com/larpcity/larp/pull/6086) | RedactedMule | Tiered residency priorities only when the DXGI local budget is at least 7 GiB; `LARP_RESIDENCY_PRIORITY=1`/`0` forces it. Reads the switch with a local three-state reader (main's `switch::asked` is not on this line). |
| Deferred rectangle read revalidates its piece | [#6194](https://github.com/larpcity/larp/pull/6194) | Yahiake | A deferred read of a texture rectangle checks its piece again and leases its arena page, instead of reading memory that moved. |
| FSR, pacing and alias-sharing switches keep the pipeline cache | [#6192](https://github.com/larpcity/larp/pull/6192) (adapted) | mihalij, Fred | Every `LARP_*` variable not listed as runtime-only entered the pipeline blobs' identity, so switching `LARP_FSR_FG_VERSION` between 3.1 and 4.0 threw away every compiled pipeline and the next session compiled them again in play. `LARP_ALIAS_SHARE` (#6192), `LARP_EVEN_PACING`, `LARP_FSR_VERSION`, `LARP_FSR_FG_VERSION` and `LARP_FSR_PROXY` are now runtime-only. |

## From other projects

| Change | Source | Author | What it does |
|---|---|---|---|
| Alias-pool host overlaps bounded to each pair's common console bytes | [skuza-oss/vodka](https://github.com/skuza-oss/vodka) `79a6612b` (LarpCity #1816) | skuza-oss, hasmangreg, ivorycrayon | Removes red, blue and purple halos along water edges and silhouettes over water. `LARP_ALIAS_OVERLAP_LIMIT=0` turns it off. The AMD line's own alias-pool residency is kept. |
| Fence wait safety-net 25 ms instead of 1 ms | [#5602](https://git.larpcity.xyz/larpcity/larp/pulls/5602) (merged on LarpCity `main`) | jstBRA | Avoids a 1 ms timer wakeup on every GPU-bound frame while the game waits on a fence. |
| Even pacing while FSR generates | [ka1qux/clancy-larp](https://github.com/ka1qux/clancy-larp) `0e56937` | ka1qux | See [Frame generation](#frame-generation). |

VODKA is NVIDIA-only (its replacement shaders target 32-lane waves); most of its other work is DLSS,
Streamline and CPU-side, so little else of it fits an AMD card. Most of iceboerg00/larp-amd is already
in LarpCity's AMD line.

## Open LarpCity pull requests

Open pull requests that applied on top of rc.4 as one squashed patch each (or with small fixes, made in
separate `Fred` commits: match arms, test module names, a duplicate `amd_host`), built and tested
together. Pull requests with real conflicts against the AMD line were left out. Each commit keeps the
pull request's author.

| Pull request | Author | Change |
|---|---|---|
| [#455](https://git.larpcity.xyz/larpcity/larp/pulls/455) | ZerefDragnee1l | fix(gpu): bound root/VB/IB/raw views and assert dispatch limit (#288, #280) |
| [#487](https://git.larpcity.xyz/larpcity/larp/pulls/487) | ForthtuN | Add optional FidelityFX RCAS sharpening after DLSS |
| [#710](https://git.larpcity.xyz/larpcity/larp/pulls/710) | X.G 孤梦 | Fix conflicting writes to shadow tile flags |
| [#747](https://git.larpcity.xyz/larpcity/larp/pulls/747) | owsware | fix(frame): return S_FALSE when frame statistics are unavailable |
| [#919](https://git.larpcity.xyz/larpcity/larp/pulls/919) | notaxeltv | fix(gpu): keep display awake for the presentation HWND |
| [#1274](https://git.larpcity.xyz/larpcity/larp/pulls/1274) | Skid-ster | fix: trim padded numeric env values |
| [#1421](https://git.larpcity.xyz/larpcity/larp/pulls/1421) | ZerefDragnee1l | fix(gpu): defer host retirement during run_own and order late compute landing |
| [#1423](https://git.larpcity.xyz/larpcity/larp/pulls/1423) | ZerefDragnee1l | fix(gpu): fix MVFG resolution scaling, active pyramid bounds, and scatter tie-breaking |
| [#1859](https://git.larpcity.xyz/larpcity/larp/pulls/1859) | wish131400 | Complete fixed-dictionary BCPack decoding for BC1 through BC7 |
| [#1957](https://git.larpcity.xyz/larpcity/larp/pulls/1957) | owsware | fix(shaders): bind the cascade tile list as R32_UINT |
| [#1998](https://git.larpcity.xyz/larpcity/larp/pulls/1998) | egemego | fix(gpu/texture): validate cached Through layouts against current resource descriptions |
| [#2001](https://git.larpcity.xyz/larpcity/larp/pulls/2001) | egemego | fix(gpu/sampler): sanitize sampler descriptors and query D3D12_OPTIONS19 aniso point-mip support |
| [#2004](https://git.larpcity.xyz/larpcity/larp/pulls/2004) | egemego | fix(gpu/rt): bounds-check meshlet decode indices and sanitize NaN/Inf vertices before BLAS builds |
| [#2018](https://git.larpcity.xyz/larpcity/larp/pulls/2018) | egemego | feat(gpu): add opt-in LARP_MIP_BIAS automatic DLSS/FSR texture LOD mip bias |
| [#2022](https://git.larpcity.xyz/larpcity/larp/pulls/2022) | RussianSanta12 | fix(hle): run the sound threads in Windows' Pro Audio class (LARP_SOUND_THREADS) (supersedes #654) |
| [#2025](https://git.larpcity.xyz/larpcity/larp/pulls/2025) | egemego | fix(gpu/resource): fix GetCopyableFootprints depth/stencil planes, 512B pitch, relative offset alignment, and packed 2x1 formats |
| [#2037](https://git.larpcity.xyz/larpcity/larp/pulls/2037) | egemego | fix(formats/texture): tighten MSAA/1D-BC layout validation and add console DXGI formats 189-191 |
| [#2095](https://git.larpcity.xyz/larpcity/larp/pulls/2095) | egemego | fix(shader/isa): fix RDNA2 bitwise abs/neg, v_cvt_rpi_i32_f32 double-rounding, v_interp_*_f16 modifiers, and image_get_lod slice read |
| [#2096](https://git.larpcity.xyz/larpcity/larp/pulls/2096) | egemego | fix(shader/wave32): track implicit dst VGPR reads in lane_uniform and use console_lane for DPP row_mask |
| [#2209](https://git.larpcity.xyz/larpcity/larp/pulls/2209) | amazedturnip | fix(mods): treat empty system dir as unknown in winmm classification |
| [#2258](https://git.larpcity.xyz/larpcity/larp/pulls/2258) | Saurabh Bhoir | fix(gameinput): correct keyboard map routing and Ctrl alias |
| [#2265](https://git.larpcity.xyz/larpcity/larp/pulls/2265) | amazedturnip | fix(loader): clamp the module path buffer in crash.rs against a panic |
| [#2313](https://git.larpcity.xyz/larpcity/larp/pulls/2313) | Mike | fix(xmem): preserve clustered physical page mappings |
| [#2434](https://git.larpcity.xyz/larpcity/larp/pulls/2434) | amazedturnip | fix(gpu/pager): refuse resource-map chunks whose size overflows the estimate |
| [#2580](https://git.larpcity.xyz/larpcity/larp/pulls/2580) | DuckCaller | perf(shader): RDNA4 f16 narrowing through `f32tof16` of an exact value |
| [#2593](https://git.larpcity.xyz/larpcity/larp/pulls/2593) | mynzjerko | fix(gpu): skip COPY-queue GLOBAL enhanced barriers on AMD by default (LARP_COPY_ENHANCED_BARRIER) |
| [#2689](https://git.larpcity.xyz/larpcity/larp/pulls/2689) | dudedicosta | fix(gpu/pager): keep the title's stream category budgets when the pool budget is lowered (map screen hang at 2000 MB) |
| [#2756](https://git.larpcity.xyz/larpcity/larp/pulls/2756) | Jean-François Morin | fix(mapmouse): world map ring under the pointer on ultrawide, with one cursor (combines #1856 and #2526) |
| [#2783](https://git.larpcity.xyz/larpcity/larp/pulls/2783) | scratchyone | fix(window): erase the picture's window black, never with the title class's brush |
| [#3040](https://git.larpcity.xyz/larpcity/larp/pulls/3040) | egemego | fix(hle/xasync): allow zeroed AsyncBlock reuse at left-behind completed call address |
| [#3063](https://git.larpcity.xyz/larpcity/larp/pulls/3063) | SavageCore | fix(input): pad-opened map no longer pops the OS cursor |
| [#3108](https://git.larpcity.xyz/larpcity/larp/pulls/3108) | BigChenga1 | fix(draw): Ultrawide Interface extra black bar fix |
| [#3123](https://git.larpcity.xyz/larpcity/larp/pulls/3123) | amazedturnip | fix(hle/dsp): guard the active-stream counter in XDspDeactivate |
| [#3197](https://git.larpcity.xyz/larpcity/larp/pulls/3197) | jfm1894 | fix(hle): save photo mode's photos, one at a time (supersedes #1010) |
| [#3231](https://git.larpcity.xyz/larpcity/larp/pulls/3231) | vanya890 | fix(pager): cap auto stream budget on 6 GiB cards |
| [#3309](https://git.larpcity.xyz/larpcity/larp/pulls/3309) | amazedturnip | fix(nvprofile): report per-exe query failures instead of aborting status |
| [#3316](https://git.larpcity.xyz/larpcity/larp/pulls/3316) | amazedturnip | fix(mods): read the full winmm.dll host path when it exceeds the 520-unit buffer |
| [#3323](https://git.larpcity.xyz/larpcity/larp/pulls/3323) | amazedturnip | fix(loader): check VirtualProtect result on after and replay stub pages |
| [#3327](https://git.larpcity.xyz/larpcity/larp/pulls/3327) | amazedturnip | fix(hle): clamp manifest SizeMB before shifting it into storage_bytes |
| [#3335](https://git.larpcity.xyz/larpcity/larp/pulls/3335) | amazedturnip | fix(agility): read the first signature hit that holds a real file version |
| [#3349](https://git.larpcity.xyz/larpcity/larp/pulls/3349) | Luis-Muller-Larp | perf(gpu/pipeline): on AMD, don't make unasked graphics pipelines only for their blob |
| [#3362](https://git.larpcity.xyz/larpcity/larp/pulls/3362) | moistman7 | fix(hooks): take out the title's limit on the camera's turn between frames (fast-turn motion vectors) |
| [#3367](https://git.larpcity.xyz/larpcity/larp/pulls/3367) | ZerefDragnee1l | fix(hooks): guard against 16-bit record-set capacity overflow in type-0x1a pushes |
| [#3431](https://git.larpcity.xyz/larpcity/larp/pulls/3431) | Pavan Rikhi | fix(gpu/samplers): list the title's last two static samplers |
| [#3500](https://git.larpcity.xyz/larpcity/larp/pulls/3500) | amazedturnip | fix(app): census stops counting title-DLL imports as missing |
| [#3517](https://git.larpcity.xyz/larpcity/larp/pulls/3517) | amazedturnip | fix(dstorage): sum record_len in u64 to prevent bounds-check wrap |
| [#3522](https://git.larpcity.xyz/larpcity/larp/pulls/3522) | amazedturnip | fix(loader): give write_if_changed a process-unique temp name |
| [#3535](https://git.larpcity.xyz/larpcity/larp/pulls/3535) | bobjoe400 | fix(shader): AMD default kill form keeps quad partners, LARP_KILLS_GO_ON=0 turns it off (stepped outlines above foliage, #3027) |
| [#3562](https://git.larpcity.xyz/larpcity/larp/pulls/3562) | Codex | fix(input): hide the stationary Windows cursor during controller play in Auto mode |
| [#3588](https://git.larpcity.xyz/larpcity/larp/pulls/3588) | amazedturnip | fix(pe): count a truncated archive member header, keep earlier imports |
| [#3601](https://git.larpcity.xyz/larpcity/larp/pulls/3601) | amazedturnip | fix(core): a combining mark takes no column in char_width |
| [#3631](https://git.larpcity.xyz/larpcity/larp/pulls/3631) | Alperen Kakcı | fix(shader/test): prefer high-performance DXGI adapter on hybrid laptops |
| [#3638](https://git.larpcity.xyz/larpcity/larp/pulls/3638) | byburak3525 | fix(hle/xasync): XTaskQueueTerminate(wait) from a task of its own queue does not wait for itself |
| [#3639](https://git.larpcity.xyz/larpcity/larp/pulls/3639) | byburak3525 | fix(hle/files): resolve `..` on short virtual-drive paths so it stops at the drive root |
| [#3641](https://git.larpcity.xyz/larpcity/larp/pulls/3641) | Altroo | fix(shader/gfx10): _g16 image address count and ds_wrap_rtn_b32 data operands |
| [#3702](https://git.larpcity.xyz/larpcity/larp/pulls/3702) | Assaf112 | fix(hle/xg): guard null output pointer in GetResourceTiling |
| [#3756](https://git.larpcity.xyz/larpcity/larp/pulls/3756) | Altroo | perf(fsr): remove temporary allocations from dispatch bookkeeping |
| [#3785](https://git.larpcity.xyz/larpcity/larp/pulls/3785) | 1vxw | fix(shader): replace water reflection tile generator 5e7cd6d3557a6c35 with explicit LDS barriers and UINT UAVs |
| [#3827](https://git.larpcity.xyz/larpcity/larp/pulls/3827) | vanya890 | fix(audio): coalesce repeated spatial init success logs |
| [#3832](https://git.larpcity.xyz/larpcity/larp/pulls/3832) | Altroo | fix(shader): apply the least level (`_cl`) of cube samples with explicit gradients |
| [#3958](https://git.larpcity.xyz/larpcity/larp/pulls/3958) | claude | fix(shaders): local-shadow trace passes lose one denoise record per wave (dxc moves a ballot into both branch arms) |
| [#4032](https://git.larpcity.xyz/larpcity/larp/pulls/4032) | TankTopGorilla | fix(gpu/queue): limit the PresentX wait override to the presenting queue (supersedes #362) |
| [#4059](https://git.larpcity.xyz/larpcity/larp/pulls/4059) | TallTeezSteez | fix(shader): run the SSR ray pre-passes wave-wide so paint and glass reflections stop showing 4x4 squares |
| [#4123](https://git.larpcity.xyz/larpcity/larp/pulls/4123) | Mateo | fix(formats): give each thick 3D depth slab its whole mip chain again, as addrlib does |
| [#4133](https://git.larpcity.xyz/larpcity/larp/pulls/4133) | ZerefDragnee1l | fix(gpu/descriptor): keep sampler heap linear fallbacks and size the null-fill block to the fill |
| [#4222](https://git.larpcity.xyz/larpcity/larp/pulls/4222) | amazedturnip | fix(hle): parse a 0x-prefixed or spaced manifest TitleId |
| [#4255](https://git.larpcity.xyz/larpcity/larp/pulls/4255) | amazedturnip | fix(game/sgd5): read a record name that holds a non-ascii byte |
| [#4307](https://git.larpcity.xyz/larpcity/larp/pulls/4307) | Duan | fix(gpu/barriers): clear pooled render targets the title discards into a read layout |
| [#4383](https://git.larpcity.xyz/larpcity/larp/pulls/4383) | T3 Code server | fix(loader/relocate): bound layout() reads by SizeOfImage |
| [#4489](https://git.larpcity.xyz/larpcity/larp/pulls/4489) | h0l0sl1c3r | fix(shader): round fused half multiply-adds once |
| [#4539](https://git.larpcity.xyz/larpcity/larp/pulls/4539) | ExzoTikStyle | fix(shader/lower): resolve SLOT_STRIDES slot_word through composite descriptors |
| [#4550](https://git.larpcity.xyz/larpcity/larp/pulls/4550) | cjt42554-crypto | fix(shader): keep inline ray extents ordered at subnormal endpoints |
| [#4558](https://git.larpcity.xyz/larpcity/larp/pulls/4558) | cjt42554-crypto | fix(storage): grant unprompted space only when it is writable |
| [#4594](https://git.larpcity.xyz/larpcity/larp/pulls/4594) | FranzCh | fix(hle/lifecycle): preserve exact windowed client size via AdjustWindowRectEx |
| [#4682](https://git.larpcity.xyz/larpcity/larp/pulls/4682) | h1nt | fix(gpu/pipeline): stop PSO retries after device loss |
| [#4871](https://git.larpcity.xyz/larpcity/larp/pulls/4871) | montesbelosent-cloud | fix(shader/replace): clamp negative TMin in seven hand-written ray-query replacements |
| [#4881](https://git.larpcity.xyz/larpcity/larp/pulls/4881) | mengxingGG | fix(hle/placement): handle SetThreadAffinityMask across all placement modes |
| [#4909](https://git.larpcity.xyz/larpcity/larp/pulls/4909) | s3lverd | fix(gpu): count the frame line's copy time in nanoseconds, and a wide refresh at its wall time |
| [#4915](https://git.larpcity.xyz/larpcity/larp/pulls/4915) | s3lverd | fix(shader): read an inline float of a 64-bit operand as a double |
| [#4916](https://git.larpcity.xyz/larpcity/larp/pulls/4916) | s3lverd | fix(shader): read an inline float of a 16-bit integer operand as its f32 bits |
| [#4927](https://git.larpcity.xyz/larpcity/larp/pulls/4927) | Saurabh Bhoir | fix(gpu/bvh): guard the console prebuild call and empty-buffer sizing |
| [#4929](https://git.larpcity.xyz/larpcity/larp/pulls/4929) | Saurabh Bhoir | fix(hle/xmem): validate the block header before freeing it |
| [#4942](https://git.larpcity.xyz/larpcity/larp/pulls/4942) | Saurabh Bhoir | fix(gpu/descriptor): retry a failed host heap make instead of caching it |
| [#4955](https://git.larpcity.xyz/larpcity/larp/pulls/4955) | Paul Michael Halstead | fix(dstorage): include file identity in decompression failure diagnostics |
| [#4974](https://git.larpcity.xyz/larpcity/larp/pulls/4974) | Saurabh Bhoir | fix(gpu/memory): leave pages past the directory offsets unmapped |
| [#5021](https://git.larpcity.xyz/larpcity/larp/pulls/5021) | Paul Michael Halstead | fix(recommend): attribute player reports in reasons instead of asserting this PC's bottleneck (#4899, #4930) |
| [#5071](https://git.larpcity.xyz/larpcity/larp/pulls/5071) | larping-clanker | fix(gpu/draw): skip untouched pre-reset heap-pass slots overlapping GPU-taken buffers |
| [#5124](https://git.larpcity.xyz/larpcity/larp/pulls/5124) | liam-mcelhaney122 | fix(gpu/host): relieve memory and retry when the host refuses a list or allocator |
| [#5125](https://git.larpcity.xyz/larpcity/larp/pulls/5125) | liam-mcelhaney122 | fix(loader/detour): place the ray tracing hook pair all or none |
| [#5126](https://git.larpcity.xyz/larpcity/larp/pulls/5126) | liam-mcelhaney122 | fix(loader/crash): check clwb decoding and loop endpoints |
| [#5130](https://git.larpcity.xyz/larpcity/larp/pulls/5130) | liam-mcelhaney122 | fix(hle/apu): bound what a converting stream holds |
| [#5174](https://git.larpcity.xyz/larpcity/larp/pulls/5174) | AntoanBG3 | fix(dlss): hand the picture to FSR or the title's own when NGX refuses the feature |
| [#5225](https://git.larpcity.xyz/larpcity/larp/pulls/5225) | Claude | fix(shader): reflections at global_illumination_quality ultra |
| [#5248](https://git.larpcity.xyz/larpcity/larp/pulls/5248) | Ewout van Mansom | AMD Anti-Lag 2: insert the per-frame delay and give the driver the title's max FPS |
| [#5255](https://git.larpcity.xyz/larpcity/larp/pulls/5255) | LouisBunt | fix(shader): emit mip 0 for image UAV getDimensions in T# reconstruction |
| [#5310](https://git.larpcity.xyz/larpcity/larp/pulls/5310) | cloph-dsp | fix(docs/launchers): hand Tee one plain line per write, so the log is the report |
| [#5370](https://git.larpcity.xyz/larpcity/larp/pulls/5370) | dtoasted | fix(shader/tests): link larp-shader's tests on hosts that are not Windows |
| [#5468](https://git.larpcity.xyz/larpcity/larp/pulls/5468) | yaro | fix(gpu/descriptor): keep backing ID3D12Resource alive inside Shifts |
| [#5494](https://git.larpcity.xyz/larpcity/larp/pulls/5494) | al-elessar | fix(larp): keep logs\play.log when larp.exe is started without a launcher |
| [#5602](https://git.larpcity.xyz/larpcity/larp/pulls/5602) | jstBRA | perf(hooks): raise fence_wait_detour WaitOnAddress timeout from 1 ms to 25 ms |

## Settings used on the RX 9070 XT

These are the values this fork was tested with. They are starting points, not requirements.

`settings.ini` (`data\7952987A\settings.ini`, or F10):

```ini
[picture]
resolution = 2560x1440          ; shown on a 1080p monitor: downsampled, sharper, no fps lost here
upscaler = fsr
frame_generation = 2x
frame_generator = fsr
motion_blur = off
vignette = off
weather_fix = on                ; game build 1.0.2.1 only, takes effect at the next start
```

`options.ini`: `frame_rate = 60`.

`user.env` beside `options.ini` (the package's launcher reads it at each start; no update replaces it):

```ini
LARP_FSR_PROXY=1          # AMD proxy swap chain for FSR frame generation (#3624): what makes FG smooth
LARP_FSR_FG_VERSION=3.1   # the car fix (#4130) works on FSR 3.1 frame generation only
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
| `LARP_FEED_DIRECT` | `1`, `inline` | off | #1931, fork |
| `LARP_FG_CAR_FIX`, `LARP_FG_CAR_SHADOW`, `LARP_FG_EDGE_FIX` | `0` to disable | on | #4130 |
| `LARP_EVEN_PACING` | `0`, `1` | on while FSR frame generation generates | clancy-larp |
| `LARP_TURN_LIMIT` | `1` keeps the title's limit | off | #3362 |
| `LARP_ALIAS_OVERLAP_LIMIT` | `0` to disable | on | vodka (#1816) |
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
$env:LARP_BUILD = 'v1.3.1-amd-9070xt.3'
cargo build --release -p larp
cargo test --release -p larp-hle -p larp-game -p larp-gpu --lib
cd C:\
subst L: /D
```

The program is `target\release\larp.exe`. The build also compiles the replacement shaders
(`shaders/replace/`) with `dxc` into `target\shader-replace\` (and its `heap-2097152\` folder),
and downloads 13 files of AMD's FidelityFX SDK v2.4.0 from GitHub for #4130 (pinned commit,
BLAKE3-checked) into `target\ffx-fg-v2.4.0\`, so the first build needs the internet.

## Installing over a LarpCity folder

1. Start from a working LarpCity **AMD** folder of the matching upstream release (the
   `v1.3.1` AMD FULL package, or `v1.3.1-amd-rc.4`), with `configure.cmd` already run.
2. Close the game, keep a copy of `bin\larp.exe`, and copy the fork's `larp.exe` over it.
3. Keep a copy of `bin\shader-replace\` and replace it with the contents of `target\shader-replace\`.
   The shaders are loaded from disk at start and checked; a bad file is refused, not used.
4. Create `user.env` beside `options.ini` with the lines in [Settings](#settings-used-on-the-rx-9070-xt)
   (at least `LARP_FSR_PROXY=1`).
5. Start the game. The first start translates part of the shaders again. The log (`logs\play.log`)
   shows the `v1.3.1-amd-9070xt.3` build, `FSR proxy: AMD FidelityFX swap chain
   enabled`, and `version=3.1.6` on the `FSR frame generation: context made` line.

## Going back

Copy the `larp.exe` and `shader-replace` folder you kept back, and delete `user.env`. Settings and saves are not changed by this fork's exe;
the shader cache it rebuilt is rebuilt again once by the older exe.

## Known limits

- The view heap is capped at 1,000,000 descriptors; the game asks for 1,245,184, so slots past
  606,782 read null (`LARP_VIEW_HEAP=uncapped` uses the 2,097,152 variants; not yet A/B tested here).
- The weather fix, vignette switch and first-person view hook only game build 1.0.2.1.
- #4130's car fix works only with FSR 3.1 frame generation. With 4.0 the log says `AMD's passes not found; off`.
- #1909, #3569, #3624, #3662, #4130 and the other pull requests above are still under review upstream
  and may change or be declined there.
- About 135 open LarpCity fixes conflict with the AMD line and are not in this build.

## Credits

This fork only collects and adapts other people's work. Thanks to:

- **LarpCity** maintainers and contributors ([larpcity/larp](https://github.com/larpcity/larp)), and
  through it VIctory ([Marvisak/VIctory](https://github.com/Marvisak/VIctory)) and CNF's original `larp`.
- **mynzjerko** (#4011), **Altroo** (#4428), **Juliano Laranjeira** (#2259),
  **Bud-Open** (#2890, #3511, #1965), **LUIS LARIOS** (#4413), **Daniel Liu** (#3662) and
  **Luislariosss** (#2578), **Ming** (#3569, and #3571 before it), **LeoooChen** (#3624),
  **scratchyone** (#1909).
- **P2xe1** (#4130, #3968, #3969), **moistman7** (#3362), **jstBRA** (#5602), **UlisesVoxer** (#1931), and the
  authors of the 100 open pull requests listed in [Open LarpCity pull requests](#open-larpcity-pull-requests).
- **skuza-oss** ([skuza-oss/vodka](https://github.com/skuza-oss/vodka)), with **hasmangreg** and **ivorycrayon** (#1816), for the alias-pool overlap limit.
- **ka1qux** ([ka1qux/clancy-larp](https://github.com/ka1qux/clancy-larp)) for even pacing with FSR frame generation and the inline feed idea.
- **iceboerg00** ([iceboerg00/larp-amd](https://github.com/iceboerg00/larp-amd)) for the sparse tiles fix.
- **Androtim** ([Androtim/MiniXS](https://github.com/Androtim/MiniXS)) for the shader guards and the title thread priority cap (#501).
- **ByBogdy** ([ByBogdy/victory-bogdy](https://github.com/ByBogdy/victory-bogdy)), whose release notes
  pointed to #3569 and #3571 and whose V1.6 measured the thread priority cap.
- Fork maintenance, conflict resolution and testing: **Fred**, with Claude Code.

## Contributing

- Bugs that also happen on upstream LarpCity belong to
  [LarpCity issues](https://git.larpcity.xyz/larpcity/larp/issues) (with `larp zip-logs`), and fixes
  are best sent there as pull requests, so every LarpCity user gets them.
- Issues in this fork are for what only happens with this build: say the build label from the log,
  your card and driver, and attach `logs\play.log`.
- When a pull request carried here is merged upstream, the fork moves to the upstream commit and drops
  its own copy.
