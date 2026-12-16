import type { components } from '@/generated/contracts/kitchen'

export type RecipeStep = {
  id: string
  instruction: string
}

export type Ingredient = {
  id: string
  description: string
}

export type RecipeTag = {
  id: string
  code: components['schemas']['RecipeTagCode']
  label: string
}

export type Recipe = {
  id: string
  name: string
  description?: string
  cookTime: string
  prepTime: string
  createdAt: string
  ingredients: Ingredient[]
  directions: RecipeStep[]
  tags: RecipeTag[]
  imageUrl: string | null
}

export type CreateRecipeInput = Pick<Recipe, 'name' | 'description' | 'cookTime' | 'prepTime'>
export type CreateIngredientInput = Omit<Ingredient, 'id'>
export type CreateRecipeStepInput = Omit<RecipeStep, 'id'>
