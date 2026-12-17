model RecipeStep {
  id: string;
  instruction: string;
}

model Ingredient {
  id: string;
  description: string;
}

enum RecipeTagCode {
  Dinner: "dinner",
  Lunch: "lunch",
  Breakfast: "breakfast",
  Dessert: "dessert",
  Snack: "snack",
  Healthy: "healthy",
  QuickAndEasy: "quick_and_easy",
  Vegetarian: "vegetarian",
  HighProtein: "high_protein",
  ComfortFood: "comfort_food",
}
model RecipeTag {
  id: string;
  code: RecipeTagCode;
  label: string;
}

model Recipe {
  id: string;
  name: string;
  description?: string;
  prep_time: int32;
  cook_time: int32;
  image_url?: string;
  ingredients: Ingredient[];
  directions: RecipeStep[];
  tags: RecipeTag[];
  created_at: utcDateTime;
}
