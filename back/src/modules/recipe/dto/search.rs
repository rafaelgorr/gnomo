use serde::Deserialize;
use validator::Validate;

#[derive(Deserialize, Validate)]
pub struct SearchRecipesDto {
    #[validate(length(
        min = 3,
        max = 10,
        message = "Valor de busca deve ter no mínimo 3 chars e no máximo 10 chars",
    ))]
    pub matcher: Option<String>,

    #[validate(length(
        min = 1,
        max = 100,
        message = "O número máximo de tags em uma receita é de 100.",
    ))]
    #[serde(default)]
    pub tag_ids: Option<Vec<String>>,
}
