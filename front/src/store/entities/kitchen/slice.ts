import { createEntityAdapter, createSlice, type EntityState } from '@reduxjs/toolkit'

import type { Recipe } from '@/domain'
import { kitchenActions } from '@/store/feature/kitchen/actions'

export const adapter = createEntityAdapter<Recipe, string>({
  sortComparer: (a, b) => a.name.localeCompare(b.name),
  selectId: (recipe) => recipe.id,
})

type KitchenState = {
  recipes: EntityState<Recipe, string>
  matchedRecipesIds: Record<string, string[]>
}

export const initialState: KitchenState = {
  recipes: adapter.getInitialState(),
  matchedRecipesIds: {},
}

const slice = createSlice({
  name: 'entities/kitchen/recipes',
  initialState,
  reducers: {},
  extraReducers: (builder) => {
    builder
      .addCase(kitchenActions.getRecipes.fulfilled, (state, action) => {
        adapter.addMany(state.recipes, action.payload)
      })
      .addCase(kitchenActions.searchRecipes.fulfilled, (state, action) => {
        adapter.upsertMany(state.recipes, action.payload)
        state.matchedRecipesIds[action.meta.arg.matcher] = action.payload.map((recipe) => recipe.id)
      })
      .addCase(kitchenActions.getRecipe.fulfilled, (state, action) => {
        adapter.upsertOne(state.recipes, action.payload)
      })
      .addCase(kitchenActions.updateRecipe.fulfilled, (state, action) => {
        adapter.upsertOne(state.recipes, action.payload)
      })
      .addCase(kitchenActions.createRecipe.fulfilled, (state, action) => {
        adapter.addOne(state.recipes, action.payload)
      })
      .addCase(kitchenActions.deleteRecipe.fulfilled, (state, action) => {
        adapter.removeOne(state.recipes, action.meta.arg.id)
      })
  },
})

const { reducer } = slice

export { reducer }
