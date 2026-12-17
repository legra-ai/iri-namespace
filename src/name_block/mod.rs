//! Sixteen bytes classified at once: the fast path for runs of ASCII name
//! characters and dots in front of [`crate::ascii_class::AsciiClass`].
//!
//! An ASCII name character is `[A-Za-z0-9_-]`: the ASCII subset of
//! `PN_CHARS` and of XML `NameChar` without `:` and `.`. [`NameBlock`]
//! classifies sixteen bytes with SSE2 on `x86_64` and NEON on `aarch64` (both
//! baseline features, so no runtime detection) and with branch-free
//! portable code elsewhere. [`DottedRun`] walks a window block by block.

mod block;
#[cfg_attr(target_arch = "x86_64", path = "lanes_sse2.rs")]
#[cfg_attr(target_arch = "aarch64", path = "lanes_neon.rs")]
#[cfg_attr(
    not(any(target_arch = "x86_64", target_arch = "aarch64")),
    path = "lanes_portable.rs"
)]
mod lanes;
mod run;

#[cfg(test)]
mod tests;

pub(crate) use block::NameBlock;
pub(crate) use run::DottedRun;
