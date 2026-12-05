use serde::Deserialize;
use validator::Validate;

#[derive(Deserialize, Validate)]
pub struct SearchRecipesDto {
    #[validate(length(
        min = 3,
        max = 10,
        message = "Valor de busca deve ter no mínimo 3 chars e no máximo 10 chars",
    ))]
    pub matcher: String,
}
