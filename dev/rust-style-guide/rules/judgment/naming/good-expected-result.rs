use std::fs::Permissions;

/// Reports older than 30 days can no longer be changed.
pub fn lock_old_report(permissions: &mut Permissions, age_days: u32) {
    let is_archived = age_days > 30;
    permissions.set_readonly(is_archived);
}

/// The report's title line, when it has any lines.
#[must_use]
pub fn title(lines: &[String]) -> Option<&str> {
    if !lines.is_empty() {
        return lines.first().map(String::as_str);
    }
    None
}
