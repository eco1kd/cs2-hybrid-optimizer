#[cfg(windows)]
use winreg::enums::*;
#[cfg(windows)]
use winreg::RegKey;

pub fn restore_mmcss_state(sys_resp: Option<u32>, net_throttle: Option<u32>) {
    #[cfg(not(windows))]
    {
        let _ = (sys_resp, net_throttle);
    }
    #[cfg(windows)]
    {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let profile_path = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
        if let Ok((key, _)) = hklm.create_subkey_with_flags(profile_path, KEY_SET_VALUE) {
            match sys_resp {
                Some(val) => { let _ = key.set_value("SystemResponsiveness", &val); }
                None => { let _ = key.delete_value("SystemResponsiveness"); }
            }
            match net_throttle {
                Some(val) => { let _ = key.set_value("NetworkThrottlingIndex", &val); }
                None => { let _ = key.delete_value("NetworkThrottlingIndex"); }
            }
        }
    }
}
