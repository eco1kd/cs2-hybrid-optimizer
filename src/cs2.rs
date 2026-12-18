use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

#[cfg(windows)]
use crate::winapi_sys::*;
#[cfg(windows)]
use winreg::enums::*;
#[cfg(windows)]
use winreg::RegKey;

pub fn get_steam_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(key) = hkcu.open_subkey_with_flags(r"Software\Valve\Steam", KEY_READ) {
            if let Ok(val) = key.get_value::<String, _>("SteamPath") {
                let p = PathBuf::from(val);
                if p.exists() {
                    return Some(p);
                }
            }
        }

        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        for subkey in [
            r"SOFTWARE\WOW6432Node\Valve\Steam",
            r"SOFTWARE\Valve\Steam",
        ] {
            if let Ok(key) = hklm.open_subkey_with_flags(subkey, KEY_READ) {
                if let Ok(val) = key.get_value::<String, _>("InstallPath") {
                    let p = PathBuf::from(val);
                    if p.exists() {
                        return Some(p);
                    }
                }
            }
        }
    }
    None
}

pub fn parse_steam_library_paths(vdf_content: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for line in vdf_content.lines() {
        if line.contains("\"path\"") {
            let parts: Vec<&str> = line.split('"').collect();
            if parts.len() >= 4 {
                let lib_path = parts[3].replace(r"\\", "\\");
                if !lib_path.is_empty() {
                    paths.push(PathBuf::from(lib_path));
                }
            }
        }
    }
    paths
}

pub fn get_cs2_path(steam_path: Option<&Path>) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        for h in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
            let root = RegKey::predef(h);
            for subkey in [
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Steam App 730",
                r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Steam App 730",
            ] {
                if let Ok(key) = root.open_subkey_with_flags(subkey, KEY_READ) {
                    if let Ok(val) = key.get_value::<String, _>("InstallLocation") {
                        let p = PathBuf::from(val);
                        if p.exists() {
                            return Some(p);
                        }
                    }
                }
            }
        }
    }

    if let Some(steam) = steam_path {
        let vdf_path = steam.join("steamapps/libraryfolders.vdf");
        if vdf_path.exists() {
            if let Ok(content) = fs::read_to_string(&vdf_path) {
                for lib_path in parse_steam_library_paths(&content) {
                    let candidate = lib_path.join("steamapps/common/Counter-Strike 2");
                    if candidate.exists() {
                        return Some(candidate);
                    }
                }
            }
        }

        let def = steam.join("steamapps/common/Counter-Strike 2");
        if def.exists() {
            return Some(def);
        }
    }

    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoreTopology {
    pub efficiency_class: u8,
    pub logical_mask: usize,
}

pub fn compute_cpu_topology_from_cores(
    cores: &[CoreTopology],
    logical_threads: usize,
) -> (usize, usize, Option<usize>) {
    if cores.is_empty() {
        return (logical_threads.max(1), logical_threads.max(1), None);
    }

    let physical_cores = cores.len().max(1);
    let max_eff = cores.iter().map(|c| c.efficiency_class).max().unwrap_or(0);
    let min_eff = cores.iter().map(|c| c.efficiency_class).min().unwrap_or(0);

    if max_eff > min_eff {
        let mut p_mask: usize = 0;
        let mut p_count: usize = 0;
        for core in cores {
            if core.efficiency_class == max_eff {
                p_mask |= core.logical_mask;
                p_count += 1;
            }
        }
        let affinity = if p_mask != 0 { Some(p_mask) } else { None };
        (p_count.max(1), logical_threads.max(1), affinity)
    } else {
        (physical_cores, logical_threads.max(1), None)
    }
}

#[cfg(windows)]
fn query_processor_cores_native() -> Option<Vec<CoreTopology>> {
    unsafe {
        let mut len: u32 = 0;
        let _ = GetLogicalProcessorInformationEx(
            RelationProcessorCore,
            std::ptr::null_mut(),
            &mut len,
        );
        if len == 0 {
            return None;
        }

        let mut buf = vec![0u8; len as usize];
        if GetLogicalProcessorInformationEx(
            RelationProcessorCore,
            buf.as_mut_ptr() as *mut SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
            &mut len,
        ) == 0
        {
            return None;
        }

        let mut cores = Vec::new();
        let mut offset = 0usize;
        let header_size = std::mem::size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>();

        while offset + header_size <= len as usize {
            let info = std::ptr::read_unaligned(
                buf.as_ptr().add(offset) as *const SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX
            );
            if info.Size == 0 {
                break;
            }
            if info.Relationship == RelationProcessorCore {
                let proc_rel = info.Anonymous.Processor;
                if proc_rel.GroupCount > 0 && proc_rel.GroupMask[0].Group == 0 {
                    cores.push(CoreTopology {
                        efficiency_class: proc_rel.EfficiencyClass,
                        logical_mask: proc_rel.GroupMask[0].Mask,
                    });
                }
            }
            offset += info.Size as usize;
        }

        if cores.is_empty() {
            None
        } else {
            Some(cores)
        }
    }
}

pub fn detect_cpu_topology() -> (usize, usize, Option<usize>) {
    let logical = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);

    #[cfg(windows)]
    {
        if let Some(cores) = query_processor_cores_native() {
            return compute_cpu_topology_from_cores(&cores, logical);
        }
    }

    (logical.max(1), logical.max(1), None)
}

pub fn kill_lingering_cs2_native() -> usize {
    #[cfg(windows)]
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return 0;
        }

        let mut pe: PROCESSENTRY32 = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32>() as u32;

        let mut killed = 0;
        if Process32First(snapshot, &mut pe) != 0 {
            loop {
                let name = std::ffi::CStr::from_ptr(pe.szExeFile.as_ptr()).to_string_lossy();
                if name.eq_ignore_ascii_case("cs2.exe") {
                    let h_proc = OpenProcess(PROCESS_TERMINATE, 0, pe.th32ProcessID);
                    if !h_proc.is_null() {
                        if TerminateProcess(h_proc, 0) != 0 {
                            killed += 1;
                        }
                        CloseHandle(h_proc);
                    }
                }
                if Process32Next(snapshot, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);
        killed
    }
    #[cfg(not(windows))]
    {
        0
    }
}

pub fn generate_autoexec(cs2_path: &Path) -> Result<(PathBuf, Option<PathBuf>), String> {
    let cfg_dir = cs2_path.join("game/csgo/cfg");
    fs::create_dir_all(&cfg_dir).map_err(|e| e.to_string())?;

    let autoexec_path = cfg_dir.join("autoexec.cfg");
    let mut backup_path = None;

    let existing_content = if autoexec_path.exists() {
        let now = chrono_timestamp();
        let b_name = format!("autoexec.backup_{}.cfg", now);
        let b_path = cfg_dir.join(b_name);
        let _ = fs::copy(&autoexec_path, &b_path);
        backup_path = Some(b_path);
        fs::read_to_string(&autoexec_path).unwrap_or_default()
    } else {
        String::new()
    };

    let opt_marker_start = "// === CS2 HYBRID OPTIMIZER START ===";
    let opt_marker_end = "// === CS2 HYBRID OPTIMIZER END ===";

    let opt_block = format!(
        "{}\n\
fps_max 0\n\
fps_max_ui 120\n\
engine_low_latency_sleep_after_client_tick true\n\
vprof_off\n\
rate 1000000\n\
{}\n",
        opt_marker_start, opt_marker_end
    );

    let new_content = if existing_content.contains(opt_marker_start) && existing_content.contains(opt_marker_end) {
        let start_idx = existing_content.find(opt_marker_start).unwrap_or(0);
        let end_idx = existing_content.find(opt_marker_end).unwrap_or(existing_content.len()) + opt_marker_end.len();
        let mut merged = existing_content[..start_idx].to_string();
        merged.push_str(&opt_block);
        if end_idx < existing_content.len() {
            merged.push_str(&existing_content[end_idx..]);
        }
        merged
    } else if existing_content.is_empty() {
        opt_block
    } else {
        format!("{}\n\n{}", existing_content.trim_end(), opt_block)
    };

    fs::write(&autoexec_path, new_content).map_err(|e| e.to_string())?;
    Ok((autoexec_path, backup_path))
}

fn chrono_timestamp() -> String {
    use std::time::SystemTime;
    let duration = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}", duration.as_secs())
}

pub fn launch_cs2(steam_path: Option<&Path>, launch_options: &str) -> bool {
    if let Some(steam) = steam_path {
        let steam_exe = steam.join("steam.exe");
        if steam_exe.exists() {
            let mut cmd = Command::new(&steam_exe);
            cmd.arg("-applaunch").arg("730");
            for opt in launch_options.split_whitespace() {
                cmd.arg(opt);
            }
            if cmd.spawn().is_ok() {
                return true;
            }
        }
    }

    Command::new("cmd")
        .args(["/C", "start", "steam://run/730"])
        .spawn()
        .is_ok()
}

pub fn boost_cs2_process_native(affinity_mask: Option<usize>) -> bool {
    #[cfg(windows)]
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return false;
        }

        let mut pe: PROCESSENTRY32 = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32>() as u32;

        let mut boosted = false;
        if Process32First(snapshot, &mut pe) != 0 {
            loop {
                let name = std::ffi::CStr::from_ptr(pe.szExeFile.as_ptr())
                    .to_string_lossy();
                if name.eq_ignore_ascii_case("cs2.exe") {
                    let h_proc = OpenProcess(
                        PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION,
                        0,
                        pe.th32ProcessID,
                    );
                    if !h_proc.is_null() {
                        if SetPriorityClass(h_proc, HIGH_PRIORITY_CLASS) != 0 {
                            boosted = true;
                        }
                        if let Some(mask) = affinity_mask {
                            let _ = SetProcessAffinityMask(h_proc, mask);
                        }
                        CloseHandle(h_proc);
                    }
                }
                if Process32Next(snapshot, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);
        boosted
    }
    #[cfg(not(windows))]
    {
        let _ = affinity_mask;
        true
    }
}

pub fn is_cs2_running() -> bool {
    #[cfg(windows)]
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut pe: PROCESSENTRY32 = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32>() as u32;
        let mut found = false;
        if Process32First(snapshot, &mut pe) != 0 {
            loop {
                let name = std::ffi::CStr::from_ptr(pe.szExeFile.as_ptr()).to_string_lossy();
                if name.eq_ignore_ascii_case("cs2.exe") {
                    found = true;
                    break;
                }
                if Process32Next(snapshot, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);
        found
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Blocks until cs2.exe exits, so the caller can keep process-bound
/// settings (such as the timer resolution) alive for the whole session.
pub fn wait_for_cs2_exit() {
    while is_cs2_running() {
        std::thread::sleep(Duration::from_secs(5));
    }
}

pub fn watch_and_boost_cs2(timeout_secs: u64, affinity_mask: Option<usize>) -> bool {
    let start = Instant::now();
    let timeout = Duration::from_secs(timeout_secs);

    while start.elapsed() < timeout {
        if boost_cs2_process_native(affinity_mask) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(1500));
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_cpu_topology_hybrid() {
        let mut cores = Vec::new();
        for i in 0..6 {
            let bit0 = 1usize << (i * 2);
            let bit1 = 1usize << (i * 2 + 1);
            cores.push(CoreTopology {
                efficiency_class: 1,
                logical_mask: bit0 | bit1,
            });
        }
        for i in 12..20 {
            cores.push(CoreTopology {
                efficiency_class: 0,
                logical_mask: 1usize << i,
            });
        }

        let (p_cores, logical, mask) = compute_cpu_topology_from_cores(&cores, 20);
        assert_eq!(p_cores, 6);
        assert_eq!(logical, 20);
        assert_eq!(mask, Some(0x0FFF));
    }

    #[test]
    fn test_compute_cpu_topology_homogeneous() {
        let cores: Vec<CoreTopology> = (0..6)
            .map(|i| CoreTopology {
                efficiency_class: 0,
                logical_mask: (1usize << (i * 2)) | (1usize << (i * 2 + 1)),
            })
            .collect();

        let (phys, logical, mask) = compute_cpu_topology_from_cores(&cores, 12);
        assert_eq!(phys, 6);
        assert_eq!(logical, 12);
        assert_eq!(mask, None);
    }

    #[test]
    fn test_compute_cpu_topology_empty_fallback() {
        let (phys, logical, mask) = compute_cpu_topology_from_cores(&[], 8);
        assert_eq!((phys, logical, mask), (8, 8, None));
    }

    #[test]
    fn test_parse_steam_library_paths() {
        let vdf = r#"
"libraryfolders"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
		"label"		""
	}
	"1"
	{
		"path"		"D:\\SteamLibrary"
		"label"		"SSD"
	}
}
"#;
        let paths = parse_steam_library_paths(vdf);
        assert_eq!(
            paths,
            vec![
                PathBuf::from(r"C:\Program Files (x86)\Steam"),
                PathBuf::from(r"D:\SteamLibrary"),
            ]
        );
    }

    #[test]
    fn test_generate_autoexec_safe_merge() {
        let tmp_root = std::env::temp_dir().join(format!(
            "cs2_opt_test_autoexec_{}",
            std::process::id()
        ));
        let cfg_dir = tmp_root.join("game/csgo/cfg");
        fs::create_dir_all(&cfg_dir).unwrap();
        let autoexec_path = cfg_dir.join("autoexec.cfg");

        fs::write(&autoexec_path, "bind \"f\" \"+lookatweapon\"\nsensitivity 1.5\n").unwrap();
        let (p, backup) = generate_autoexec(&tmp_root).unwrap();
        assert_eq!(p, autoexec_path);
        assert!(backup.is_some());

        let content1 = fs::read_to_string(&autoexec_path).unwrap();
        assert!(content1.contains("bind \"f\" \"+lookatweapon\""));
        assert!(content1.contains("sensitivity 1.5"));
        assert!(content1.contains("rate 1000000"));
        assert!(!content1.contains("voice_modenable"));

        let with_tail = format!("{}\nalias \"+jumpthrow\" \"+jump;-attack\"\n", content1);
        fs::write(&autoexec_path, with_tail).unwrap();
        let _ = generate_autoexec(&tmp_root).unwrap();
        let content2 = fs::read_to_string(&autoexec_path).unwrap();

        assert_eq!(
            content2.matches("// === CS2 HYBRID OPTIMIZER START ===").count(),
            1
        );
        assert!(content2.contains("sensitivity 1.5"));
        assert!(content2.contains("alias \"+jumpthrow\" \"+jump;-attack\""));

        let _ = fs::remove_dir_all(&tmp_root);
    }
}
