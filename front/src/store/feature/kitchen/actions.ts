import { createAsyncThunk } from '@reduxjs/toolkit'

import * as kitchenApi from '@/api/kitchen'

export const prefix = 'features/kitchen'

export const kitchenActions = {
  getRecipes: createAsyncThunk(`${prefix}/getRecipes`, async (_, thunkApi) => {
    try {
      const result = await kitchenApi.getRecipes()

      return result
    } catch (e) {
      return thunkApi.rejectWithValue(e)
    }
  }),
  searchRecipes: createAsyncThunk(
    `${prefix}/searchRecipes`,
    async (input: kitchenApi.SearchRecipes['input'], thunkApi) => {
      try {
        const result = await kitchenApi.searchRecipes(input)

        return result
      } catch (e) {
        return thunkApi.rejectWithValue(e)
      }
    },
  ),
  getRecipe: createAsyncThunk(
    `${prefix}/getRecipe`,
    async (params: kitchenApi.GetRecipe['input'], thunkApi) => {
      try {
        const result = await kitchenApi.getRecipe(params)

        return result
      } catch (e) {
        return thunkApi.rejectWithValue(e)
      }
    },
  ),
  createRecipe: createAsyncThunk(
    `${prefix}/createRecipe`,
    async (params: kitchenApi.CreateRecipe['input'], thunkApi) => {
      try {
        const result = await kitchenApi.createRecipe(params)

        return result
      } catch (e) {
        return thunkApi.rejectWithValue(e)
      }
    },
  ),
  updateRecipe: createAsyncThunk(
    `${prefix}/updateRecipe`,
    async (params: kitchenApi.UpdateRecipe['input'], thunkApi) => {
      try {
        const result = await kitchenApi.updateRecipe(params)

        return result
      } catch (e) {
        return thunkApi.rejectWithValue(e)
      }
    },
  ),
  updateRecipeImage: createAsyncThunk(
    `${prefix}/updateRecipeImage`,
    async (params: kitchenApi.UpdateRecipeImage['input'], thunkApi) => {
      try {
        const result = await kitchenApi.updateRecipeImage(params)

        return result
      } catch (e) {
        return thunkApi.rejectWithValue(e)
      }
    },
  ),
  generateRecipeImage: createAsyncThunk(
    `${prefix}/generateRecipeImage`,
    async (params: kitchenApi.GenerateRecipeImage['input'], thunkApi) => {
      try {
        const result = await kitchenApi.generateRecipeImage(params)

        return result
      } catch (e) {
        return thunkApi.rejectWithValue(e)
      }
    },
  ),
  deleteRecipeImage: createAsyncThunk(
    `${prefix}/deleteRecipeImage`,
    async (params: kitchenApi.DeleteRecipeImage['input'], thunkApi) => {
      try {
        const result = await kitchenApi.deleteRecipeImage(params)

        return result
      } catch (e) {
        return thunkApi.rejectWithValue(e)
      }
    },
  ),
  deleteRecipe: createAsyncThunk(
    `${prefix}/deleteRecipe`,
    async (params: kitchenApi.DeleteRecipe['input'], thunkApi) => {
      try {
        const result = await kitchenApi.deleteRecipe(params)

        return result
      } catch (e) {
        return thunkApi.rejectWithValue(e)
      }
    },
  ),
  getRecipeTags: createAsyncThunk(`${prefix}/getRecipeTags`, async (_, thunkApi) => {
    try {
      const result = await kitchenApi.getRecipeTags()

      return result
    } catch (e) {
      return thunkApi.rejectWithValue(e)
    }
  }),
} as const
