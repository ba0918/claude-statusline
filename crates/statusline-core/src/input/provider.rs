use std::ffi::OsStr;

use serde_json::{Map, Value};

use super::{Input, NoData, Reader, agy, claude};

/// The program providing the session state on standard input.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Provider {
    #[default]
    Claude,
    Agy,
}

struct Definition {
    name: &'static str,
    host_name: &'static str,
    read: fn(Reader, &Map<String, Value>) -> Input,
}

impl Provider {
    pub const SUPPORTED: &[Self] = &[Self::Claude, Self::Agy];

    fn definition(self) -> Definition {
        match self {
            Self::Claude => Definition {
                name: "claude",
                host_name: "Claude Code",
                read: claude::read,
            },
            Self::Agy => Definition {
                name: "agy",
                host_name: "Antigravity CLI",
                read: agy::read,
            },
        }
    }

    pub fn from_name(name: &OsStr) -> Option<Self> {
        Self::SUPPORTED.iter().copied().find(|p| p.name() == name)
    }

    pub fn name(self) -> &'static str {
        self.definition().name
    }

    pub fn host_name(self) -> &'static str {
        self.definition().host_name
    }

    /// Reads this provider's input; anything but a JSON object is [`NoData`].
    pub fn parse(self, bytes: &[u8]) -> Result<Input, NoData> {
        let root: Value = serde_json::from_slice(bytes).map_err(|_| NoData)?;
        let root = root.as_object().ok_or(NoData)?;
        Ok((self.definition().read)(Reader::default(), root))
    }
}
