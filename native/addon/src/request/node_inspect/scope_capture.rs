use super::*;
use crate::native_script::read_word;
use sha2::{Digest, Sha256};

const WINDOW: usize = 800;
const MAX_WINDOW: usize = 80_000;
const PAGE_SAMPLES: usize = 2_000;
const LOCK_PROVIDER: Uid = Uid {
    a: 0xd2038d6e,
    b: 0x3169,
    c: 0x4681,
    d: [0xaa, 0x3c, 0xd5, 0xa3, 0xd0, 0x9a, 0x8a, 0x86],
};
const CCL_UUID: [u8; 16] = [
    0xe8, 0xdd, 0xc8, 0x75, 0x4b, 0xd9, 0x35, 0x41, 0x92, 0xc6, 0xbb, 0x7f, 0xb4, 0x59, 0xa8, 0x82,
];
const EFFECTS_UUID: [u8; 16] = [
    0xcc, 0x2a, 0x5f, 0xbd, 0x96, 0xa4, 0x32, 0x31, 0x9d, 0x30, 0xdb, 0x78, 0x2e, 0x03, 0xbe, 0x20,
];

type TryLock = unsafe extern "C" fn(*mut c_void, i32) -> bool;
type Unlock = unsafe extern "C" fn(*mut c_void, i32);

struct LockGuard<'a> {
    lock: &'a Owned,
    unlock: Unlock,
}

impl Drop for LockGuard<'_> {
    fn drop(&mut self) {
        unsafe { (self.unlock)(self.lock.0, 0) };
    }
}

fn slot(object: usize, offset: usize) -> Option<usize> {
    read_word(read_word(object, 0)?, offset)
}

fn image_base(address: usize, uuid: [u8; 16]) -> Option<usize> {
    let mut info = DlInfo {
        file: ptr::null(),
        base: ptr::null_mut(),
        symbol: ptr::null(),
        address: ptr::null_mut(),
    };
    let located = unsafe { dladdr(address as *const c_void, &mut info) };
    (located != 0 && image_uuid(info.base) == Some(uuid)).then_some(info.base as usize)
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Renderer {
    owner: usize,
    task: usize,
    parent: usize,
    effect_runner: usize,
}

impl Renderer {
    fn observe(route: &GraphRoute, image: usize, effect: usize) -> Option<Self> {
        let node = route.graph.node.0 as usize;
        let graph = node.checked_sub(0x30)?;
        if route.graph._canonical.0 as usize != node.checked_sub(0x18)?
            || read_word(node, 0)? != image + 0x1b7af00
            || read_word(graph, 0)? != image + 0x1b7abb8
            || read_word(graph, 0x1a8)? as u8 != 1
        {
            return None;
        }
        let owner = read_word(graph, 0x1a0)?;
        let task = read_word(owner, 0x358)?;
        let parent = read_word(task, 0x48)?;
        if read_word(owner, 0)? != image + 0x1b91480
            || read_word(task, 0)? != image + 0x1b755d8
            || read_word(parent, 0)? != image + 0x1b72c18
            || read_word(parent, 0x30)? != image + 0x1b72ef0
        {
            return None;
        }
        let mut candidate = read_word(task, 0x118)?;
        for method in [0xc842e0, 0xcc5be0, 0xbeea04, 0xba1350] {
            if slot(candidate, 0x148)? != image + method
                || (method == 0xc842e0 && read_word(candidate, 0x1f0)? == 0)
            {
                return None;
            }
            let list = read_word(candidate, 0x198)?;
            let count = read_word(candidate, 0x1a0)? as u32;
            if !(1..=64).contains(&count) {
                return None;
            }
            let child = read_word(list, 0)?;
            if read_word(candidate, 0x198)? != list || read_word(candidate, 0x1a0)? as u32 != count
            {
                return None;
            }
            candidate = child;
        }
        if slot(candidate, 0x148)? != image + 0xbdb1dc
            || slot(candidate, 0x1e0)? != image + 0xbd9fd4
            || read_word(candidate, 0x680)? != effect
        {
            return None;
        }
        Some(Self {
            owner,
            task,
            parent,
            effect_runner: candidate,
        })
    }
}

fn capture_dsp(effect: usize, image: usize) -> Option<(usize, usize)> {
    if slot(effect, 0x3b0)? != image + 0xba864c {
        return None;
    }
    let component = read_word(effect, 0x398)?;
    let process = slot(component, 0x60)?;
    let effects = image_base(process, EFFECTS_UUID)?;
    if read_word(component, 0)? != effects + 0x507310 || process != effects + 0x23fcc8 {
        return None;
    }
    let dsp = read_word(component, 0xb8)?;
    (read_word(dsp, 0)? == effects + 0x5064d8
        && slot(dsp, 0x170)? == effects + 0x331ec
        && slot(dsp, 0x1c0)? == effects + 0x33414)
        .then_some((component, dsp))
}

#[derive(PartialEq, Eq)]
struct CaptureHeader {
    window: u32,
    oneshot: bool,
    triggered: bool,
    count: u32,
}

fn header(dsp: usize) -> Option<CaptureHeader> {
    let window_and_mode = read_word(dsp, 0x1998)?;
    let trigger = (read_word(dsp, 0x19c0)? >> 40) as u8;
    (trigger <= 1).then_some(CaptureHeader {
        window: window_and_mode as u32,
        oneshot: (window_and_mode >> 48) as u8 == 1,
        triggered: trigger == 1,
        count: read_word(dsp, 0x19c8)? as u32,
    })
}

fn lane_addresses(dsp: usize) -> Option<[usize; 3]> {
    let describe = |offset| {
        let address = read_word(dsp, offset)?;
        let capacity = read_word(dsp, offset + 0x10)? as u32;
        (address != 0 && address % 128 == 0 && capacity == 80_000).then_some(address)
    };
    let [a, b, c] = [0x18f8, 0x1910, 0x1928].map(describe);
    let (a, b, c) = (a?, b?, c?);
    (a != b && b != c && a != c).then_some([a, b, c])
}

fn copy_lanes(addresses: [usize; 3], samples: &mut [&mut [f32]; 3]) -> Result<(), String> {
    for (lane, address) in samples.iter_mut().zip(addresses) {
        let bytes = std::mem::size_of_val(*lane) as u64;
        let mut copied = 0;
        let status = unsafe {
            mach_vm_read_overwrite(
                mach_task_self_,
                address as u64,
                bytes,
                lane.as_mut_ptr() as u64,
                &mut copied,
            )
        };
        if status != 0 || copied != bytes {
            return Err("Scope sample allocation could not be read completely".into());
        }
    }
    Ok(())
}

fn validate_samples(lanes: &[&[f32]; 3]) -> Result<(), &'static str> {
    let samples = || lanes.iter().flat_map(|lane| lane.iter());
    if samples().any(|sample| !sample.is_finite()) {
        return Err("Scope held capture contains a non-finite sample");
    }
    // Restoring settings can zero the arrays while leaving a completed header.
    if samples().all(|sample| *sample == 0.0) {
        return Err("Scope held capture contains only zero samples and may have been cleared");
    }
    Ok(())
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::native_script::request) struct PageRequest {
    offset: usize,
    expected_capture_sha256: Option<String>,
}

impl PageRequest {
    fn validate(&self) -> Result<(), &'static str> {
        if self.offset >= MAX_WINDOW {
            return Err("Scope capture page offset is outside the supported range");
        }
        match self.expected_capture_sha256.as_deref() {
            Some(digest)
                if digest.len() == 64
                    && digest
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) =>
            {
                Ok(())
            }
            None if self.offset == 0 => Ok(()),
            _ => Err("Scope continuation requires the lowercase SHA-256 from the first page"),
        }
    }
}

fn capture_page(lanes: &[&[f32]; 3], page: &PageRequest) -> Result<Value, &'static str> {
    let window = lanes[0].len();
    if page.offset >= window {
        return Err("Scope capture page offset exceeds the current window");
    }
    // Hash the full locked copy, including its width, before returning any slice.
    // Identical sample content shares a digest regardless of capture time.
    let mut digest = Sha256::new();
    digest.update(b"fsp-scope-held-samples-v1\0");
    digest.update((window as u32).to_le_bytes());
    for lane in lanes {
        for sample in *lane {
            // The JavaScript bridge serializes either signed zero as JSON zero.
            let bits = if *sample == 0.0 { 0 } else { sample.to_bits() };
            digest.update(bits.to_le_bytes());
        }
    }
    let digest = format!("{:x}", digest.finalize());
    if page
        .expected_capture_sha256
        .as_ref()
        .is_some_and(|expected| expected != &digest)
    {
        return Err("Scope capture content changed since the first page");
    }
    let end = (page.offset + PAGE_SAMPLES).min(window);
    let [a, b, c] = lanes.map(|lane| &lane[page.offset..end]);
    Ok(json!({
        "window_samples": window,
        "source": "held_scope_dsp",
        "page": {
            "offset": page.offset,
            "sample_count": end - page.offset,
            "next_offset": (end < window).then_some(end),
            "capture_sha256": digest,
        },
        "lanes": { "a": a, "b": b, "c": c },
    }))
}

pub(in crate::native_script::request) fn observe(
    ctx: &Context<'_>,
    effect: usize,
    image: usize,
    page: Option<&PageRequest>,
) -> Result<Value, String> {
    let capacity = if let Some(page) = page {
        page.validate()?;
        MAX_WINDOW
    } else {
        WINDOW
    };
    let mut samples: [Vec<f32>; 3] = std::array::from_fn(|_| vec![0.0; capacity]);
    let route = GraphRoute::capture(ctx)?;
    let renderer = Renderer::observe(&route, image, effect)
        .ok_or("Scope renderer is outside the verified graph layout")?;
    let (component, dsp) =
        capture_dsp(effect, image).ok_or("Scope DSP is outside the verified layout")?;
    let provider = query((renderer.parent + 0x30) as *mut c_void, &LOCK_PROVIDER)
        .ok_or("Scope renderer lock provider is unavailable")?;
    if provider.0 as usize != renderer.parent + 0x40
        || read_word(provider.0 as usize, 0) != Some(image + 0x1b72fb8)
        || slot(provider.0 as usize, 0x18) != Some(image + 0xda7bc8)
    {
        return Err("Scope renderer lock provider layout changed".into());
    }
    let get_lock: Borrowed = unsafe { method(provider.0, 3) };
    let lock_object = unsafe { get_lock(provider.0) };
    let lock = lock_object as usize;
    let try_slot = slot(lock, 0x20).ok_or("Scope mixer lock is unavailable")?;
    let ccl = image_base(try_slot, CCL_UUID).ok_or("Scope mixer lock image is unverified")?;
    if read_word(renderer.parent, 0x78) != Some(lock)
        || read_word(lock, 0) != Some(ccl + 0x10c560)
        || try_slot != ccl + 0x8d670
        || slot(lock, 0x28) != Some(ccl + 0x8d690)
    {
        return Err("Scope mixer lock layout changed".into());
    }
    let lock = hold(lock_object).ok_or("Scope mixer lock detached")?;
    route.check()?;
    ctx.check()?;
    let still_current = || {
        Renderer::observe(&route, image, effect) == Some(renderer)
            && read_word(renderer.parent, 0x78) == Some(lock.0 as usize)
            && read_word(effect, 0x398) == Some(component)
            && read_word(component, 0xb8) == Some(dsp)
    };
    let try_lock: TryLock = unsafe { method(lock.0, 4) };
    let unlock: Unlock = unsafe { method(lock.0, 5) };
    if !unsafe { try_lock(lock.0, 0) } {
        return Err("Scope mixer lock is busy".into());
    }
    let guard = LockGuard {
        lock: &lock,
        unlock,
    };
    if !still_current() {
        return Err("Scope renderer or DSP changed during capture".into());
    }
    let before = header(dsp).ok_or("Scope capture header is unavailable")?;
    let window = before.window as usize;
    if !before.oneshot
        || !before.triggered
        || before.count != before.window
        || !(window == WINDOW || (page.is_some() && window == MAX_WINDOW))
    {
        return Err(if page.is_some() {
            "Scope paged read requires a complete 800- or 80000-sample Oneshot capture"
        } else {
            "Scope read requires a complete 800-sample Oneshot capture"
        }
        .into());
    }
    let addresses = lane_addresses(dsp).ok_or("Scope sample allocation layout changed")?;
    let [a, b, c] = &mut samples;
    copy_lanes(
        addresses,
        &mut [&mut a[..window], &mut b[..window], &mut c[..window]],
    )?;
    if header(dsp).as_ref() != Some(&before)
        || lane_addresses(dsp) != Some(addresses)
        || !still_current()
    {
        return Err("Scope capture changed during the read".into());
    }
    drop(guard);
    route.check()?;
    ctx.check()?;
    let lanes = samples.each_ref().map(|lane| &lane[..window]);
    validate_samples(&lanes)?;
    if let Some(page) = page {
        return Ok(capture_page(&lanes, page)?);
    }
    Ok(json!({
        "window_samples": WINDOW,
        "source": "held_scope_dsp",
        "lanes": { "a": lanes[0], "b": lanes[1], "c": lanes[2] },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleared_sample_arrays_are_rejected_even_with_signed_zero() {
        let mut lanes = [[0.0; WINDOW]; 3];
        lanes[1][0] = -0.0;
        assert!(validate_samples(&lanes.each_ref().map(|lane| lane.as_slice())).is_err());
        lanes[2][WINDOW - 1] = f32::MIN_POSITIVE;
        assert_eq!(
            validate_samples(&lanes.each_ref().map(|lane| lane.as_slice())),
            Ok(())
        );
        lanes[0][0] = f32::NAN;
        assert!(validate_samples(&lanes.each_ref().map(|lane| lane.as_slice())).is_err());
    }

    #[test]
    fn a_continuation_requires_the_same_complete_capture_content() {
        let mut lanes: [Vec<f32>; 3] = std::array::from_fn(|_| vec![0.0; MAX_WINDOW]);
        lanes[0][0] = f32::MIN_POSITIVE;
        lanes[1][PAGE_SAMPLES] = 0.25;
        lanes[2][MAX_WINDOW - 1] = -0.5;
        let first = PageRequest {
            offset: 0,
            expected_capture_sha256: None,
        };
        assert!(first.validate().is_ok());
        let snapshot = |lanes: &[Vec<f32>; 3], page: &PageRequest| {
            capture_page(&lanes.each_ref().map(|lane| lane.as_slice()), page)
        };
        let result = snapshot(&lanes, &first).unwrap();
        assert_eq!(result["window_samples"], MAX_WINDOW);
        assert_eq!(result["page"]["next_offset"], PAGE_SAMPLES);
        assert_eq!(result["lanes"]["a"].as_array().unwrap().len(), PAGE_SAMPLES);
        let digest = result["page"]["capture_sha256"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(result.to_string().len() < crate::native_script::request::MAX_RESPONSE_BYTES);
        let mut continuation = PageRequest {
            offset: PAGE_SAMPLES,
            expected_capture_sha256: None,
        };
        assert!(continuation.validate().is_err());
        continuation.expected_capture_sha256 = Some(digest);
        assert!(continuation.validate().is_ok());
        let next = snapshot(&lanes, &continuation).unwrap();
        assert_eq!(next["lanes"]["b"][0], 0.25);
        let last = PageRequest {
            offset: MAX_WINDOW - PAGE_SAMPLES,
            ..continuation
        };
        let result = snapshot(&lanes, &last).unwrap();
        assert_eq!(result["lanes"]["c"][PAGE_SAMPLES - 1], -0.5);
        assert!(result["page"]["next_offset"].is_null());
        lanes[1][17] = -0.0;
        assert!(snapshot(&lanes, &last).is_ok());
        lanes[0][0] = 0.5;
        assert_eq!(
            snapshot(&lanes, &last).unwrap_err(),
            "Scope capture content changed since the first page"
        );
    }
}
