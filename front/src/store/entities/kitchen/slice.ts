import { createEntityAdapter, createSlice, type EntityState } from '@reduxjs/toolkit'
import { hash } from 'ohash'

import type { Recipe, RecipeTag } from '@/domain'
import { kitchenActions } from '@/store/feature/kitchen/actions'

export const adapter = createEntityAdapter<Recipe, string>({
  sortComparer: (a, b) => a.name.localeCompare(b.name),
  selectId: (recipe) => recipe.id,
})

type KitchenState = {
  recipes: EntityState<Recipe, string>
  matchedRecipesIds: Record<string, string[]>
  tags: RecipeTag[]
}

export const initialState: KitchenState = {
  recipes: adapter.getInitialState(),
  matchedRecipesIds: {},
  tags: [],
}

const slice = createSlice({
  name: 'entities/kitchen/recipes',
  initialState,
  reducers: {},
  extraReducers: (builder) => {
    builder
      .addCase(kitchenActions.getRecipes.fulfilled, (state, action) => {
        adapter.upsertMany(state.recipes, action.payload)
      })
      .addCase(kitchenActions.searchRecipes.fulfilled, (state, action) => {
        adapter.upsertMany(state.recipes, action.payload)
        const { matcher = '', tagIds = [] } = action.meta.arg
        const index = hash({ matcher, tagIds })
        state.matchedRecipesIds[index] = action.payload.map((recipe) => recipe.id)
      })
      .addCase(kitchenActions.getRecipe.fulfilled, (state, action) => {
        adapter.upsertOne(state.recipes, action.payload)
      })
      .addCase(kitchenActions.updateRecipe.fulfilled, (state, action) => {
        adapter.upsertOne(state.recipes, action.payload)
      })
      .addCase(kitchenActions.updateRecipeImage.fulfilled, (state, action) => {
        adapter.updateOne(state.recipes, {
          id: action.meta.arg.id,
          changes: { imageUrl: action.payload.url },
        })
      })
      .addCase(kitchenActions.generateRecipeImage.fulfilled, (state, action) => {
        adapter.updateOne(state.recipes, {
          id: action.meta.arg.id,
          changes: { imageUrl: action.payload.url },
        })
      })
      .addCase(kitchenActions.createRecipe.fulfilled, (state, action) => {
        adapter.addOne(state.recipes, action.payload)
      })
      .addCase(kitchenActions.deleteRecipe.fulfilled, (state, action) => {
        adapter.removeOne(state.recipes, action.meta.arg.id)
      })
      .addCase(kitchenActions.getRecipeTags.fulfilled, (state, action) => {
        state.tags = action.payload
      })
  },
})

const { reducer } = slice

export { reducer }
