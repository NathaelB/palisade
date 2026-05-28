#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    HiddenContent,
    RoleInjection,
    Encoded,
    StructuralAnomaly,
    Semantic,
}

impl Category {
    pub const ALL: [Category; 5] = [
        Category::HiddenContent,
        Category::RoleInjection,
        Category::Encoded,
        Category::StructuralAnomaly,
        Category::Semantic,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Category::HiddenContent => "HiddenContent",
            Category::RoleInjection => "RoleInjection",
            Category::Encoded => "Encoded",
            Category::StructuralAnomaly => "StructuralAnomaly",
            Category::Semantic => "Semantic",
        }
    }
}
