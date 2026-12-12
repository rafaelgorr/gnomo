import { createSelector } from '@reduxjs/toolkit'
import { hash } from 'ohash'

import type { StoreState } from '@/store'
import { selectors as entitiesSelectors } from '@/store/entities/kitchen'

export const getMatcher = (state: StoreState) => state.ui.recipe.matcher
export const getSelectedTagIds = (state: StoreState) => state.ui.recipe.selectedTagIds
export const getCheckedTagIds = createSelector(
  [(state: StoreState) => state.ui.recipe.selectedTagIds],
  (selectedTagIds) =>
    Object.entries(selectedTagIds)
      .filter(([, checked]) => checked)
      .map(([id]) => id),
)

export const getCheckedTagIdsLenght = (state: StoreState) =>
  Object.values(state.ui.recipe.selectedTagIds).filter(Boolean).length
export const getFormState = (state: StoreState) => state.ui.recipe.formState

export const getMatchedRecipes = createSelector(
  [getMatcher, getCheckedTagIds, entitiesSelectors.getMatchedRecipes, entitiesSelectors.getRecipes],
  (matcher, selectedTagIds, matchedRecipeIds, recipes) => {
    if (matcher.length > 0 || selectedTagIds.length > 0) {
      const index = hash({ matcher, tagIds: selectedTagIds })
      const matcherRecipeIds = matchedRecipeIds[index] || []
      if (matcherRecipeIds.length > 0) {
        return recipes.filter((recipe) => matcherRecipeIds.includes(recipe.id))
      }
    }
    return recipes
  },
)
