#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Open,
    Paid,
    Void,
}

/// Fields that share a suffix: right as they are, so `struct_field_names` stays out of the set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct History {
    pub created_at: u64,
    pub updated_at: u64,
    pub deleted_at: Option<u64>,
}
