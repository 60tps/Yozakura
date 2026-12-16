//! Optional local refraction renderer. No screen data is retained by the module.
include!("../src/optics/shared.rs");
include!("../src/optics/kernel.rs");

/// # Safety
/// Caller provides a valid v1 profile and disjoint buffers of len pixels.
#[no_mangle]
pub unsafe extern "system" fn yozakura_refract_v1(
    profile: *const Profile,
    src: *const u32,
    dst: *mut u32,
    len: usize,
) -> bool {
    if profile.is_null() || src.is_null() || dst.is_null() {
        return false;
    }
    let p = *profile;
    let [_, _, w, h] = p.bounds;
    if w <= 0
        || h <= 0
        || w as usize * h as usize != len
        || len > 64 * 1024 * 1024
        || (p.dock && h < 72)
    {
        return false;
    }
    std::panic::catch_unwind(|| {
        let frame = refract(p, std::slice::from_raw_parts(src, len));
        std::ptr::copy_nonoverlapping(frame.as_ptr(), dst, len);
    })
    .is_ok()
}
