import { createSelector } from '@reduxjs/toolkit'

import type { StoreState } from '@/store'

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
