mod commands;
mod state;

use commands::{get_default_rules, get_platform_capabilities, scan_text, validate_rule};
use state::GuardianState;

pub fn run() {
    tauri::Builder::default()
        .manage(GuardianState::new())
        .invoke_handler(tauri::generate_handler![
            scan_text,
            get_default_rules,
            validate_rule,
            get_platform_capabilities
        ])
        .run(tauri::generate_context!())
        .expect("failed to run clipboard guardian");
}
