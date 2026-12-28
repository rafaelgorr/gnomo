import "../../../entities/recipe.tsp";

model UpdateRecipeInput is OmitProperties<
  Recipe,
  "id" | "image_url" | "ingredients" | "directions" | "tags" | "created_at"
>;
model UpdateIngredientInput is OmitProperties<Ingredient, "id">;
model UpdateRecipeStepInput is OmitProperties<RecipeStep, "id">;

model UpdateRecipeRequest {
  recipe: UpdateRecipeInput;
  ingredients: UpdateIngredientInput[];
  directions: UpdateRecipeStepInput[];
  tag_ids: string[];
}

model UpdateRecipeResponse {
  recipe: RecipeOutput;
}

model UpdateRecipeImageResponse {
  url: string;
}

model GenerateRecipeImageResponse {
  url: string;
}
