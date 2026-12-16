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
            format!("title: \"{}\"", self.title),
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
        if !self.steps.is_empty() {
            output.push("".to_owned());
        }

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

        output.push("".to_owned());

        output.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe_with_steps(steps: Vec<(&str, StepNode)>) -> (RecipeNode, Vec<String>) {
        let (ids, steps) = steps
            .into_iter()
            .map(|(id, step)| (id.to_string(), step))
            .unzip();
        let ast = RecipeNode {
            title: "Sofrito".to_string(),
            steps,
            ..Default::default()
        };
        (ast, ids)
    }

    fn to_mermaid(steps: Vec<(&str, StepNode)>) -> String {
        let (ast, ids) = recipe_with_steps(steps);
        Generator::new(ast, ids).to_mermaid()
    }

    fn step(action: &str) -> StepNode {
        StepNode {
            action: action.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn test_to_mermaid_without_steps_only_outputs_header() {
        let output = to_mermaid(vec![]);

        assert_eq!(
            output.trim_end(),
            "---\ntitle: \"Sofrito\"\n---\nstateDiagram-v2"
        );
    }

    #[test]
    fn test_to_mermaid_chains_steps_from_start_to_end() {
        let output = to_mermaid(vec![("chop", step("Chop")), ("fry", step("Fry"))]);

        assert!(output.contains("    chop: Chop\n    fry: Fry\n"));
        assert!(output.ends_with("    [*] --> chop\n    chop --> fry\n    fry --> [*]\n"));
    }

    #[test]
    fn test_to_mermaid_outputs_all_step_fields() {
        let output = to_mermaid(vec![(
            "sauté_onion",
            StepNode {
                ingredients: vec!["onion".to_string(), "salt".to_string()],
                termination: Some("5 mins".to_string()),
                note: Some("Stir often".to_string()),
                ..step("Sauté")
            },
        )]);

        assert!(output.contains(
            "    sauté_onion: Sauté\n    note right of sauté_onion\n        Stir often\n    end note\n"
        ));
        assert!(output.ends_with(
            r"    [*] --> sauté_onion: onion\nsalt
    sauté_onion --> sauté_onion: 5 mins
    sauté_onion --> [*]
"
        ));
    }
}
