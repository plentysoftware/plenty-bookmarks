//! Notifications (design handover §7.9): Reading reminders, Broken links, and Plenty Core's sync problems, each with
//! its own channel the person can turn off.

/// The channels: (id, name's word).
pub const CHANNELS: &[(&str, &str)] =
    &[("reminders", "bm_ch_reminders"), ("broken", "bm_ch_broken")];

/// The reading reminder's number.
pub const REMINDER: i32 = 0x424D01;
/// The broken links notification's number.
pub const BROKEN: i32 = 0x424D02;

/// A link's own reminder number (Remind me to read this).
pub fn link_number(link: &str) -> i32 {
    let h = link.bytes().fold(0x811C_9DC5u32, |a, b| {
        (a ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    0x4000_0000 | (h & 0x0FFF_FFFF) as i32
}
