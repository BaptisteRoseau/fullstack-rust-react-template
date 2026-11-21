#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub limit: u8,
    pub starting_after: Option<String>,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            limit: 10,
            starting_after: None,
        }
    }
}
