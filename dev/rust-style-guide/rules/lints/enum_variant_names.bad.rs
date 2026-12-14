// expect: clippy::enum_variant_names
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    StatusOpen,
    StatusPaid,
    StatusVoid,
}
