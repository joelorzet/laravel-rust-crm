#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectTopic {
    Archived,
}

impl ProjectTopic {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Archived => "project.archived",
        }
    }
}
