#[cfg(windows)]
use crate::winapi_sys::*;

#[cfg(windows)]
unsafe extern "system" fn console_ctrl_handler(_ctrl_type: u32) -> BOOL {
    restore_timer_resolution();
    0
}

pub fn register_console_ctrl_handler() {
    #[cfg(windows)]
    unsafe {
        let _ = SetConsoleCtrlHandler(Some(console_ctrl_handler), 1);
    }
}

#[cfg(windows)]
fn disable_timer_resolution_throttling() {
    unsafe {
        let state = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
            StateMask: 0,
        };
        let _ = SetProcessInformation(
            GetCurrentProcess(),
            ProcessPowerThrottling,
            &state as *const PROCESS_POWER_THROTTLING_STATE as *const std::ffi::c_void,
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        );
    }
}

pub fn request_high_precision_timer() -> Option<f64> {
    #[cfg(windows)]
    unsafe {
        disable_timer_resolution_throttling();

        let mut max_res = 0u32;
        let mut min_res = 0u32;
        let mut cur_res = 0u32;

        if NtQueryTimerResolution(&mut max_res, &mut min_res, &mut cur_res) != 0 {
            return None;
        }

        let target_res = if max_res > 0 { max_res } else { min_res };
        let mut actual = 0u32;
        let status = NtSetTimerResolution(target_res, 1, &mut actual);
        if status == 0 {
            let applied = if actual > 0 { actual } else { target_res };
            Some(applied as f64 / 10000.0)
        } else {
            None
        }
    }
    #[cfg(not(windows))]
    {
        Some(0.5)
    }
}

pub fn restore_timer_resolution() {
    #[cfg(windows)]
    unsafe {
        let mut actual = 0u32;
        NtSetTimerResolution(0, 0, &mut actual);
    }
}
