import "../../../entities/recipe.tsp";

model RecipeOutput is Recipe;
model ListRecipeOutput is PickProperties<
  Recipe,
  "id" | "name" | "description" | "prep_time" | "cook_time" | "created_at"
>;

model GetRecipesResponse {
  recipes: RecipeOutput[];
}

model GetRecipeResponse {
  recipe: RecipeOutput;
}

model SearchRecipesResponse {
  recipes: ListRecipeOutput[];
}
