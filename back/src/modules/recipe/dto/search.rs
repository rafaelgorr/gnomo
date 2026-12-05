use serde::Deserialize;
use validator::Validate;

#[derive(Deserialize, Validate)]
pub struct SearchRecipesDto {
    #[validate(length(
        min = 1,
        max = 100,
        message = "O nome da receita deve ter no máximo tamanho 100.",
    ))]
    pub name: Option<String>,

    #[validate(length(
        min = 1,
        max = 500,
        message = "Recipe description must be 500 characters"
    ))]
    pub description: Option<String>,
}
