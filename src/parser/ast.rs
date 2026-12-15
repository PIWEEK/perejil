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
    pub ingredients: Vec<String>,
    pub termination: Option<String>,
    pub note: Option<String>,
}

impl Default for StepNode {
    fn default() -> Self {
        Self {
            action: "".to_string(),
            location: Location::default(),
            ingredients: vec![],
            termination: None,
            note: None,
        }
    }
}
