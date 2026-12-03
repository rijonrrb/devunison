pub mod hardware;
use devunison_core::{PlatformAdapter, PlatformFacts};

pub struct Host;
impl PlatformAdapter for Host {
    fn facts(&self) -> PlatformFacts {
        PlatformFacts {
            os: std::env::consts::OS.into(),
            architecture: std::env::consts::ARCH.into(),
            logical_processors: std::thread::available_parallelism()
                .ok()
                .and_then(|n| u32::try_from(n.get()).ok()),
            total_memory_bytes: total_memory(),
            native_adapter: cfg!(windows),
        }
    }
}
#[cfg(windows)]
fn total_memory() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: MEMORYSTATUSEX is a C struct initialized to zero with the required size.
    // The function writes only into this live, correctly sized buffer.
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    (ok != 0 && status.ullTotalPhys > 0).then_some(status.ullTotalPhys)
}
#[cfg(not(windows))]
fn total_memory() -> Option<u64> {
    None
} // macOS native implementation intentionally deferred.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_facts_match_target() {
        let facts = Host.facts();
        assert_eq!(facts.os, std::env::consts::OS);
        assert_eq!(facts.architecture, std::env::consts::ARCH);
        assert_eq!(facts.native_adapter, cfg!(windows));
    }
    #[cfg(windows)]
    #[test]
    fn memory_is_available() {
        assert!(Host.facts().total_memory_bytes.unwrap_or_default() > 0);
    }
}
