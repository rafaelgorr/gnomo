import "../../../entities/recipe.tsp";

using TypeSpec.Http;

model CreateRecipeInput is OmitProperties<
  Recipe,
  "id" | "image_url" | "ingredients" | "directions" | "tags" | "created_at"
>;
model CreateIngredientInput is OmitProperties<Ingredient, "id">;
model CreateRecipeStepInput is OmitProperties<RecipeStep, "id">;

model CreateRecipeRequest {
  recipe: CreateRecipeInput;
  ingredients: CreateIngredientInput[];
  directions: CreateRecipeStepInput[];
  tag_ids: string[];
}

model CreateRecipeResponse {
  recipe: RecipeOutput;
}

model UpdateRecipeImageResponse {
  url: string;
}
