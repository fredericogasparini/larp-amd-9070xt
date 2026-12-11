//! Environment-variable feature flags for GPU CPU-overhead optimizations.
//! Every optimization defaults to ON; set `<FLAG>=0` or `<FLAG>=off` to
//! disable it for A/B testing without rebuilding. Each says its state once,
//! at info level.

use std::sync::OnceLock;

#[inline]
pub(crate) fn env_bool(cell: &OnceLock<bool>, var: &str, label: &str) -> bool {
    *cell.get_or_init(|| {
        let on = flag_on(std::env::var_os(var).as_deref());
        tracing::info!(on, "perf: {label} ({var})");
        on
    })
}

/// Whether a flag's value leaves its optimization on: unset, or anything but
/// `0` / `off`. The value is trimmed first: `set LARP_OPT_COPY_BATCH=0 ` in a
/// `.cmd` keeps the space, and the switch must still turn the path off.
fn flag_on(value: Option<&std::ffi::OsStr>) -> bool {
    value
        .and_then(|v| v.to_str())
        .map(str::trim)
        .is_none_or(|v| v != "0" && !v.eq_ignore_ascii_case("off"))
}

#[inline]
pub(crate) fn fast_heap_tables() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_FAST_HEAP_TABLES", "fast heap table cache")
}

#[inline]
pub(crate) fn opt_copy_batch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_COPY_BATCH", "copy-upload batching & coalescing")
}

#[inline]
pub(crate) fn opt_view_mirror() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_VIEW_MIRROR", "descriptor view mirror fast path")
}

#[inline]
pub(crate) fn opt_list_reuse() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_LIST_REUSE", "command-list reset/recycle fast path")
}

#[inline]
pub(crate) fn opt_release_held() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_RELEASE_HELD",
        "non-blocking release_held + bounded COM reaper",
    )
}

/// Whether to install the title's native fence wait detour on supported builds.
pub fn opt_fence_wait() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_FENCE_WAIT", "title fence wait")
}

#[inline]
pub(crate) fn opt_skip_untouched_lists() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_SKIP_UNTOUCHED_LISTS",
        "skip submitting untouched title command lists",
    )
}

/// `LARP_UPLOAD_SINGLEFLIGHT` (on by default; `0` to disable): of the threads that find no upload arena with room
/// (`texevents::upload_then`), one makes it and the others wait for it, not each their own (a
/// burst of 12 to 14 heaps of 128 MiB, 1.6 s of `CreateHeap`, nearly all let go again).
#[inline]
pub(crate) fn upload_singleflight() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_UPLOAD_SINGLEFLIGHT", "one upload arena made at a time")
}

/// `LARP_UPLOAD_AHEAD` (on by default; `0` to disable): the next upload arena of `texevents` is made
/// by `crate::ahead`'s thread when the current one is three quarters used, and a heap of `crate::heaps`
/// for upload memory is made ahead when no other has a 32 MiB piece free; emptied ones are kept.
#[inline]
pub(crate) fn upload_ahead() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_UPLOAD_AHEAD", "upload memory made ahead and kept")
}

/// `LARP_COPIES_PLACED` (on by default; `0` to disable): the card's copies of buffer
/// objects (`Shadow::uploaded_copy`) are placed with other copies in heaps of
/// `crate::ownedslab`, made ahead by `crate::ahead`'s thread, instead of each
/// a committed buffer made resident at a title thread's bind; and no copy's
/// heap is made on the thread that places a copy.
#[inline]
pub(crate) fn copies_placed() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_COPIES_PLACED", "copies placed in heaps made ahead")
}

/// Whether the host GPU is AMD RDNA4 (gfx12) and not under Wine; see [`set_rdna4`].
static RDNA4: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Set once when the device is made (before the first translation or
/// submission): the RDNA4-only defaults follow it. NVIDIA, Intel, RDNA2/3 and
/// vkd3d-proton hosts keep what they had.
pub(crate) fn set_rdna4(on: bool) {
    RDNA4.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether [`set_rdna4`] said the host GPU is RDNA4.
pub(crate) fn is_rdna4() -> bool {
    RDNA4.load(std::sync::atomic::Ordering::Relaxed)
}

/// The DXGI `DeviceId`s of shipping AMD RDNA4 (gfx12) products that the RDNA4
/// lowering is verified for. An exact list, not a range: an ID that is not on
/// it, including an unknown one next to these, keeps the general lowering.
const RDNA4_DEVICE_IDS: [u32; 3] = [
    0x7550, // Navi 48: RX 9070 XT / 9070 / 9070 GRE
    0x7551, // Navi 48: Radeon AI PRO R9700
    0x7590, // Navi 44: RX 9060 XT / 9060
];

/// Whether an adapter is AMD RDNA4 (gfx12): only ever an AMD one (`is_amd`,
/// [`crate::host::Host::is_amd`]), then only a `DeviceId` in
/// [`RDNA4_DEVICE_IDS`]. Nothing at run time overrides it (`larp translate`
/// targets RDNA4 offline with `LARP_RDNA4=1` instead).
pub(crate) fn is_rdna4_adapter(is_amd: bool, device: u32) -> bool {
    is_amd && RDNA4_DEVICE_IDS.contains(&device)
}

#[cfg(test)]
mod tests {
    use super::{flag_on, is_rdna4_adapter};
    use std::ffi::OsStr;

    #[test]
    fn unset_or_other_values_leave_the_optimization_on() {
        assert!(flag_on(None));
        assert!(flag_on(Some(OsStr::new("1"))));
        assert!(flag_on(Some(OsStr::new("on"))));
        assert!(flag_on(Some(OsStr::new(""))));
    }

    #[test]
    fn zero_or_off_turn_it_off_even_with_spaces() {
        for v in ["0", "off", "OFF", "Off", "0 ", " 0", "off ", "\t0\r\n"] {
            assert!(
                !flag_on(Some(OsStr::new(v))),
                "{v:?} should turn the flag off"
            );
        }
    }

    /// AMD RDNA4 adapters by device ID; RDNA2/3, CDNA and other vendors are not.
    #[test]
    fn rdna4_is_the_architecture_not_the_vendor() {
        for (vendor, device, rdna4) in [
            (0x1002, 0x7550, true), // Navi 48: RX 9070 XT / 9070 / 9070 GRE
            (0x1002, 0x7551, true), // Navi 48: AI PRO R9700
            (0x1002, 0x7590, true), // Navi 44: RX 9060 XT / 9060
            // Unlisted IDs between and around the listed ones are not RDNA4.
            (0x1002, 0x754F, false),
            (0x1002, 0x7552, false),
            (0x1002, 0x7560, false),
            (0x1002, 0x758F, false),
            (0x1002, 0x7591, false),
            (0x1002, 0x759F, false),
            (0x1002, 0x744C, false), // Navi 31: RX 7900 XTX (RDNA3)
            (0x1002, 0x7480, false), // Navi 33: RX 7600 (RDNA3)
            (0x1002, 0x73BF, false), // Navi 21: RX 6900 XT (RDNA2)
            (0x1002, 0x75A0, false), // MI350 (CDNA 4)
            (0x1002, 0x150E, false), // Strix Point iGPU (RDNA 3.5)
            (0x10DE, 0x7550, false), // NVIDIA, whatever the device ID
            (0x8086, 0x7550, false), // Intel
        ] {
            assert_eq!(
                is_rdna4_adapter(vendor == 0x1002, device),
                rdna4,
                "{vendor:#x}:{device:#x}"
            );
        }
        // An RDNA4 device ID on another vendor is not RDNA4.
        assert!(!is_rdna4_adapter(false, 0x7551));
    }
}
