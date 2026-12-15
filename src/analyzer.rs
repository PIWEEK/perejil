use std::collections::HashSet;

use crate::parser::ast::{RecipeNode, StepNode};

const MERMAID_RESERVED: &[&str] = &[
    "state", "note", "class", "classdef", "style", "scale", "click", "href", "default",
];

#[derive(Debug, Clone)]
pub struct Analyzer;

impl Analyzer {
    pub fn generate_action_ids(ast: &RecipeNode) -> Vec<String> {
        let mut generated = HashSet::new();

        ast.steps
            .iter()
            .map(|step| {
                let id = unique(step_id(step), &generated);
                generated.insert(id.clone());
                id
            })
            .collect()
    }
}

// returns a sanitized id with an ingredient, if available
fn step_id(step: &StepNode) -> String {
    let action_name = sanitize_for_mermaid(&step.action);
    if let Some(ingredient) = &step.ingredients.first() {
        let ingredient_name = sanitize_for_mermaid(ingredient);
        format!("{action_name}_{ingredient_name}")
    } else {
        action_name
    }
}

// Returns the candidate, or the first available `_N` suffix, where N >= 2.
fn unique(candidate: String, generated: &HashSet<String>) -> String {
    let reserved = MERMAID_RESERVED
        .iter()
        .any(|r| r.eq_ignore_ascii_case(&candidate));
    if !reserved && !generated.contains(&candidate) {
        return candidate;
    }
    (2..)
        .map(|n| format!("{candidate}_{n}"))
        .find(|id| !generated.contains(id))
        .expect("No available id found")
}

// Replaces characters not allowed in a Mermaid state id with `_`. Also, lowercases.
fn sanitize_for_mermaid(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if is_id_char(c) {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    out.truncate(out.trim_end_matches('_').len());
    out.to_lowercase()
}

// Whitespace and these characters end an id token or start other syntax.
fn is_id_char(c: char) -> bool {
    !c.is_whitespace()
        && !c.is_control()
        && !matches!(
            c,
            ':' | '-' | '{' | '}' | '%' | '#' | ';' | ',' | '"' | '[' | ']' | '<' | '>' | '@'
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(action: &str, ingredients: &[&str]) -> StepNode {
        StepNode {
            action: action.to_string(),
            ingredients: ingredients.iter().map(|i| i.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn test_generate_action_ids() {
        let ast = RecipeNode {
            steps: vec![
                step("Sauté", &["onion", "garlic"]),
                step("Simmer", &[]),
                step("Sauté", &["tomato"]),
                step("simmer", &[]),
                step("Sauté", &["Onion"]),
                step("Note", &[]),
                step("Add", &["extra-virgin olive oil"]),
                step("炒める", &["玉ねぎ"]),
            ],
            ..Default::default()
        };

        assert_eq!(
            Analyzer::generate_action_ids(&ast),
            vec![
                "sauté_onion",
                "simmer",
                "sauté_tomato",
                "simmer_2",
                "sauté_onion_2",
                "note_2",
                "add_extra_virgin_olive_oil",
                "炒める_玉ねぎ",
            ]
        );
    }
}
