use crate::contracts::kitchen::models::RecipeTagCode;

impl PartialEq for RecipeTagCode {
    fn eq(&self, other: &Self) -> bool {
        let self_code = serde_json::to_value(&self)
            .unwrap()
            .as_str()
            .unwrap()
            .to_string();

        let other_code = serde_json::to_value(&other)
            .unwrap()
            .as_str()
            .unwrap()
            .to_string();

        self_code == other_code
    }
}

impl PartialOrd for RecipeTagCode {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let self_code = serde_json::to_value(&self)
            .unwrap()
            .as_str()
            .unwrap()
            .to_string();

        let other_code = serde_json::to_value(&other)
            .unwrap()
            .as_str()
            .unwrap()
            .to_string();

        Some(self_code.cmp(&other_code))
    }
}
