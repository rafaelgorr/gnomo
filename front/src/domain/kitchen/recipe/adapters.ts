import { match } from 'ts-pattern'

import type { components } from '@/generated/contracts/kitchen'

import type {
  CreateIngredientInput,
  CreateRecipeInput,
  CreateRecipeStepInput,
  Ingredient,
  Recipe,
  RecipeStep,
  RecipeTag,
} from './types'

//#region API -> DOMAIN

const mapRecipeStepToDomain = (step: components['schemas']['RecipeStep']): RecipeStep => ({
  id: step.id,
  instruction: step.instruction,
})

const mapIngredientToDomain = (ingredient: components['schemas']['Ingredient']): Ingredient => ({
  id: ingredient.id,
  description: ingredient.description,
})

const mapRecipeTagLabelToDomain = (tag: components['schemas']['RecipeTag']): RecipeTag['label'] =>
  match(tag.code)
    .with('breakfast', () => 'Café da manhã')
    .with('comfort_food', () => 'Comida afetiva')
    .with('dessert', () => 'Sobremesa')
    .with('dinner', () => 'Janta')
    .with('healthy', () => 'Saudável')
    .with('high_protein', () => 'Alto em proteina')
    .with('lunch', () => 'Almoço')
    .with('quick_and_easy', () => 'Rápido e fácil')
    .with('snack', () => 'Lanche')
    .with('vegetarian', () => 'Vegetariano')
    .exhaustive()

export const mapRecipeTagToDomain = (tag: components['schemas']['RecipeTag']): RecipeTag => ({
  id: tag.id,
  code: tag.code,
  label: mapRecipeTagLabelToDomain(tag),
})

export const mapRecipeToDomain = (recipe: components['schemas']['RecipeOutput']): Recipe => ({
  id: recipe.id,
  name: recipe.name,
  description: recipe.description,
  cookTime: recipe.cook_time.toString(),
  prepTime: recipe.prep_time.toString(),
  createdAt: recipe.created_at,
  ingredients: recipe.ingredients.map(mapIngredientToDomain),
  directions: recipe.directions.map(mapRecipeStepToDomain),
  tags: recipe.tags.map(mapRecipeTagToDomain),
  imageUrl: recipe.image_url ?? null,
})

export const mapListRecipeToDomain = (
  recipe: components['schemas']['ListRecipeOutput'],
): Recipe => ({
  id: recipe.id,
  name: recipe.name,
  description: recipe.description,
  cookTime: recipe.cook_time.toString(),
  prepTime: recipe.prep_time.toString(),
  createdAt: recipe.created_at,
  directions: [],
  ingredients: [],
  tags: recipe.tags.map(mapRecipeTagToDomain),
  imageUrl: recipe.image_url ?? null,
})

//#region DOMAIN -> API

const mapRecipeStepToApi = (
  step: CreateRecipeStepInput,
): components['schemas']['CreateRecipeStepInput'] => ({
  instruction: step.instruction,
})

const mapIngredientToApi = (
  ingredient: CreateIngredientInput,
): components['schemas']['CreateIngredientInput'] => ({
  description: ingredient.description,
})

export type MapRecipeToApiParams = {
  recipe: CreateRecipeInput
  ingredients: CreateIngredientInput[]
  directions: CreateRecipeStepInput[]
  tags: string[]
}

export const mapCreateRecipeToApi = (
  params: MapRecipeToApiParams,
): components['schemas']['CreateRecipeRequest'] => {
  const { directions, ingredients, recipe } = params
  return {
    recipe: {
      name: recipe.name,
      description: recipe.description,
      cook_time: Number(recipe.cookTime),
      prep_time: Number(recipe.prepTime),
    },
    ingredients: ingredients.map(mapIngredientToApi),
    directions: directions.map(mapRecipeStepToApi),
    tag_ids: params.tags,
  }
}
