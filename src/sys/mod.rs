//! Direct system call wrappers. This is the ONLY module allowed to use
//! `unsafe`; everything else is `deny(unsafe_code)`.

pub mod hostname;
pub mod ifaddrs;
pub mod misc;
pub mod passwd;
pub mod statvfs;
pub mod statx;
pub mod term;
pub mod uname;
