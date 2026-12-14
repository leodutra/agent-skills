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
    pub fn messages(&self) -> &[String] {
        &self.messages
    }
}

pub mod port {
    use std::num::{NonZeroU16, ParseIntError};
    use std::str::FromStr;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Port(NonZeroU16);

    impl Port {
        #[must_use]
        pub const fn get(self) -> u16 {
            self.0.get()
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
    #[error("port must be a number from 1 to 65535")]
    pub struct ParsePortError(#[from] ParseIntError);

    impl FromStr for Port {
        type Err = ParsePortError;

        fn from_str(raw: &str) -> Result<Self, Self::Err> {
            Ok(Self(raw.parse()?))
        }
    }
}
