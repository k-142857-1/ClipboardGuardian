mod commands;
mod local_data;
mod state;

use commands::{get_default_rules, get_platform_capabilities, scan_text, validate_rule};
use local_data::{load_local_data, save_custom_rules, set_agreement_version};
use state::GuardianState;

pub fn run() {
    tauri::Builder::default()
        .manage(GuardianState::new())
        .invoke_handler(tauri::generate_handler![
            scan_text,
            get_default_rules,
            validate_rule,
            get_platform_capabilities,
            load_local_data,
            save_custom_rules,
            set_agreement_version
        ])
        .run(tauri::generate_context!())
        .expect("failed to run clipboard guardian");
}
