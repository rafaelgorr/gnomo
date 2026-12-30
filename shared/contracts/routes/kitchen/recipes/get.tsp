import "../../../entities/recipe.tsp";

model RecipeOutput is Recipe;
model ListRecipeOutput is PickProperties<
  Recipe,
  "id" | "name" | "description" | "image_url" | "prep_time" | "cook_time" | "tags" | "created_at"
>;

model GetRecipesResponse {
  recipes: ListRecipeOutput[];
}

model GetRecipeResponse {
  recipe: RecipeOutput;
}

model SearchRecipesResponse {
  recipes: ListRecipeOutput[];
}

model GetRecipeTagsResponse {
  tags: RecipeTag[];
}
