use crate::parser::ast::{RecipeNode, StepNode};

#[derive(Debug, Clone)]
pub(crate) struct Generator {
    title: String,
    steps: Vec<(String, StepNode)>,
}

impl Generator {
    pub fn new(ast: RecipeNode, ids: Vec<String>) -> Self {
        Self {
            title: ast.title,
            steps: ids.into_iter().zip(ast.steps).collect(),
        }
    }

    pub fn to_mermaid(&self) -> String {
        let mut output: Vec<String> = vec![];
        // print title and diagram type
        output.extend([
            "---".to_owned(),
            format!("title: {}", self.title),
            "---".to_owned(),
        ]);
        output.push("stateDiagram-v2".to_owned());

        // print node definitions
        for (id, step) in self.steps.iter() {
            output.push(format!("    {}: {}", id, step.action));
            if let Some(note) = &step.note {
                output.push(format!(
                    "    note right of {id}\n        {note}\n    end note"
                ));
            }
        }
        output.push("\n".to_owned());

        let mut last_action = "[*]";
        for (id, step) in self.steps.iter() {
            let mut line = format!("{last_action} --> {id}");
            if !step.ingredients.is_empty() {
                line += &format!(": {}", step.ingredients.join("\\n"));
            }
            output.push(format!("    {line}"));

            if let Some(termination) = &step.termination {
                output.push(format!("    {id} --> {id}: {termination}"));
            }

            last_action = id;
        }

        if last_action != "[*]" {
            output.push(format!("    {last_action} --> [*]"));
        }

        output.join("\n")
    }
}
