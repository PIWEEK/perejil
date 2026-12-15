use crate::Location;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RecipeNode {
    pub title: String,
    pub steps: Vec<StepNode>,
    pub location: Location,
}

impl Default for RecipeNode {
    fn default() -> Self {
        Self {
            title: "".to_string(),
            steps: vec![],
            location: Location::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StepNode {
    pub action: String,
    pub location: Location,
}
