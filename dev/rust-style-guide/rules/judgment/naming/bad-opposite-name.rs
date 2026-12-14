use std::fs::Permissions;

/// Reports older than 30 days can no longer be changed.
pub fn lock_old_report(permissions: &mut Permissions, age_days: u32) {
    let is_editable = age_days <= 30;
    permissions.set_readonly(!is_editable);
}
