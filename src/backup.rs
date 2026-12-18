use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[cfg(windows)]
use winreg::enums::*;
#[cfg(windows)]
use winreg::RegKey;

pub const BACKUP_FILE_NAME: &str = "optimizer_backup.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TcpInterfaceBackup {
    pub subkey_name: String,
    pub tcp_ack_frequency: Option<u32>,
    pub tcp_nodelay: Option<u32>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemBackup {
    /// `true` for backups created by v2.3.x, which also changed TCP, MMCSS,
    /// Win32PrioritySeparation and DisablePagingExecutive. Those tweaks were
    /// removed in v2.4.0, but old backups still revert them. New backups set
    /// this to `false` so that revert never touches those settings.
    #[serde(default = "default_true")]
    pub legacy_tweaks: bool,
    pub timestamp_unix: u64,
    pub power_plan_guid: Option<String>,
    pub tcp_interfaces: Vec<TcpInterfaceBackup>,
    pub system_responsiveness: Option<u32>,
    pub network_throttling_index: Option<u32>,
    pub win32_priority_separation: Option<u32>,
    pub disable_paging_executive: Option<u32>,
    pub app_capture_enabled: Option<u32>,
    pub game_dvr_enabled: Option<u32>,
    pub fullscreen_opt_entry: Option<String>,
    pub autoexec_backup_path: Option<String>,
}

impl SystemBackup {
    pub fn save_to_file(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Err("Backup file does not exist".to_string());
        }
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let backup: SystemBackup = serde_json::from_str(&content).map_err(|e| e.to_string())?;
        Ok(backup)
    }

    pub fn capture_current_state(cs2_path: Option<&Path>) -> Self {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let power_plan_guid = crate::system::get_active_power_plan_guid();

        let tcp_interfaces = Vec::new();
        let (app_capture_enabled, game_dvr_enabled) = crate::system::get_gamebar_state();

        let mut fullscreen_opt_entry = None;
        if let Some(cs2) = cs2_path {
            fullscreen_opt_entry = crate::system::get_fullscreen_optimizations_state(cs2);
        }

        SystemBackup {
            legacy_tweaks: false,
            timestamp_unix: now,
            power_plan_guid,
            tcp_interfaces,
            system_responsiveness: None,
            network_throttling_index: None,
            win32_priority_separation: None,
            disable_paging_executive: None,
            app_capture_enabled,
            game_dvr_enabled,
            fullscreen_opt_entry,
            autoexec_backup_path: None,
        }
    }

    pub fn restore(&self, cs2_path: Option<&Path>) -> Vec<String> {
        let mut report = Vec::new();

        if let Some(ref guid) = self.power_plan_guid {
            if crate::system::set_power_plan_guid(guid) {
                report.push(format!("Power plan restored to: {}", guid));
            } else {
                report.push(format!("Failed to restore power plan: {}", guid));
            }
        }

        if self.legacy_tweaks {
            #[cfg(windows)]
            {
                let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
                let base_path = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";
                let mut restored_count = 0;
                for iface in &self.tcp_interfaces {
                    let sub_path = format!(r"{}\{}", base_path, iface.subkey_name);
                    if let Ok(key) = hklm.open_subkey_with_flags(&sub_path, KEY_SET_VALUE) {
                        match iface.tcp_ack_frequency {
                            Some(val) => { let _ = key.set_value("TcpAckFrequency", &val); }
                            None => { let _ = key.delete_value("TcpAckFrequency"); }
                        }
                        match iface.tcp_nodelay {
                            Some(val) => { let _ = key.set_value("TCPNoDelay", &val); }
                            None => { let _ = key.delete_value("TCPNoDelay"); }
                        }
                        restored_count += 1;
                    }
                }
                report.push(format!("Restored TCP settings on {} interfaces", restored_count));
            }

            crate::network::restore_mmcss_state(self.system_responsiveness, self.network_throttling_index);
            report.push("Restored MMCSS SystemResponsiveness and NetworkThrottlingIndex".to_string());

            crate::system::restore_win32_priority_separation(self.win32_priority_separation);
            report.push(format!(
                "Restored Win32PrioritySeparation to {:?}",
                self.win32_priority_separation
            ));

            crate::system::restore_disable_paging_executive(self.disable_paging_executive);
            report.push(format!(
                "Restored DisablePagingExecutive to {:?}",
                self.disable_paging_executive
            ));

        }

        crate::system::restore_gamebar_state(self.app_capture_enabled, self.game_dvr_enabled);
        report.push("Restored Xbox GameBar and GameDVR state".to_string());

        if let Some(cs2) = cs2_path {
            crate::system::restore_fullscreen_optimizations(cs2, self.fullscreen_opt_entry.as_deref());
            report.push("Restored Fullscreen Optimizations registry flags for cs2.exe".to_string());
        }

        if let Some(ref backup_str) = self.autoexec_backup_path {
            let backup_p = PathBuf::from(backup_str);
            if backup_p.exists() {
                if let Some(cs2) = cs2_path {
                    let target_cfg = cs2.join("game/csgo/cfg/autoexec.cfg");
                    if fs::copy(&backup_p, &target_cfg).is_ok() {
                        report.push(format!("Restored autoexec.cfg from {:?}", backup_p));
                    }
                }
            }
        }

        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_backup_roundtrip_json() {
        let tmp_file = std::env::temp_dir().join(format!(
            "cs2_opt_test_backup_{}.json",
            std::process::id()
        ));

        let original = SystemBackup {
            legacy_tweaks: false,
            timestamp_unix: 1700000000,
            power_plan_guid: Some("381b4222-f694-41f0-9685-ff5bb260df2e".to_string()),
            tcp_interfaces: vec![TcpInterfaceBackup {
                subkey_name: "{ABC-123}".to_string(),
                tcp_ack_frequency: Some(2),
                tcp_nodelay: None,
            }],
            system_responsiveness: Some(20),
            network_throttling_index: Some(10),
            win32_priority_separation: Some(2),
            disable_paging_executive: Some(0),
            app_capture_enabled: Some(1),
            game_dvr_enabled: Some(1),
            fullscreen_opt_entry: None,
            autoexec_backup_path: Some("autoexec.backup_1700000000.cfg".to_string()),
        };

        original.save_to_file(&tmp_file).unwrap();
        let loaded = SystemBackup::load_from_file(&tmp_file).unwrap();

        assert_eq!(loaded.timestamp_unix, original.timestamp_unix);
        assert_eq!(loaded.power_plan_guid, original.power_plan_guid);
        assert_eq!(loaded.tcp_interfaces.len(), 1);
        assert_eq!(loaded.tcp_interfaces[0].subkey_name, "{ABC-123}");
        assert_eq!(loaded.tcp_interfaces[0].tcp_ack_frequency, Some(2));
        assert_eq!(loaded.tcp_interfaces[0].tcp_nodelay, None);
        assert_eq!(loaded.win32_priority_separation, Some(2));

        assert!(!loaded.legacy_tweaks);

        let _ = fs::remove_file(&tmp_file);
    }

    #[test]
    fn test_old_backup_without_flag_is_legacy() {
        let json = r#"{
            "timestamp_unix": 1,
            "power_plan_guid": null,
            "tcp_interfaces": [],
            "system_responsiveness": 20,
            "network_throttling_index": 10,
            "win32_priority_separation": 2,
            "disable_paging_executive": null,
            "app_capture_enabled": null,
            "game_dvr_enabled": null,
            "fullscreen_opt_entry": null,
            "autoexec_backup_path": null
        }"#;
        let loaded: SystemBackup = serde_json::from_str(json).unwrap();
        assert!(loaded.legacy_tweaks);
        assert_eq!(loaded.system_responsiveness, Some(20));
    }
}
