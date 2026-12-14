#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    messages: Vec<String>,
}

impl User {
    #[must_use]
    pub const fn new(messages: Vec<String>) -> Self {
        Self { messages }
    }

    #[must_use]
    pub fn user_messages(&self) -> &[String] {
        &self.messages
    }
}
