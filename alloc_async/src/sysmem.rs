use std::io;

/// Parse `MemTotal` (reported in kB) out of `/proc/meminfo` text.
pub(crate) fn parse_meminfo_total(text: &str) -> Option<usize> {
    let line = text.lines().find(|l| l.starts_with("MemTotal:"))?;
    let kb: usize = line.split_whitespace().nth(1)?.parse().ok()?;
    kb.checked_mul(1024)
}

/// Parse a cgroup memory limit file: a byte count, or `max` for unlimited.
pub(crate) fn parse_cgroup_limit(text: &str) -> Option<usize> {
    text.trim().parse().ok()
}

/// `percent`% of `total`, without overflow.
pub(crate) fn percent_of(total: usize, percent: u32) -> usize {
    (total as u128 * percent as u128 / 100) as usize
}

/// Physical memory available to this process, in bytes: the machine's
/// `MemTotal`, or the container's cgroup limit if that is lower. Linux only.
pub fn physical_memory() -> io::Result<usize> {
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/meminfo")?;
        let mut total = parse_meminfo_total(&text)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no MemTotal in /proc/meminfo"))?;
        for path in ["/sys/fs/cgroup/memory.max", "/sys/fs/cgroup/memory/memory.limit_in_bytes"] {
            if let Some(limit) = std::fs::read_to_string(path).ok().as_deref().and_then(parse_cgroup_limit) {
                total = total.min(limit);
            }
        }
        Ok(total)
    }
    #[cfg(not(target_os = "linux"))]
    {
        Err(io::Error::new(io::ErrorKind::Unsupported, "physical memory size is only read on Linux"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meminfo() {
        let t = "MemTotal:       16314508 kB\nMemFree:  100 kB\n";
        assert_eq!(parse_meminfo_total(t), Some(16314508 * 1024));
        assert_eq!(parse_meminfo_total("MemFree: 1 kB\n"), None);
        assert_eq!(parse_meminfo_total("MemTotal: lots kB\n"), None);
    }

    #[test]
    fn cgroup() {
        assert_eq!(parse_cgroup_limit("536870912\n"), Some(536870912));
        assert_eq!(parse_cgroup_limit("max\n"), None);
    }

    #[test]
    fn percent() {
        assert_eq!(percent_of(1000, 50), 500);
        assert_eq!(percent_of(1000, 100), 1000);
        assert_eq!(percent_of(usize::MAX, 100), usize::MAX); // no overflow
        assert_eq!(percent_of(usize::MAX, 50), usize::MAX / 2);
    }
}
