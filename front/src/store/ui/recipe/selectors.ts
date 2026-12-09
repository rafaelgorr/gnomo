import type { StoreState } from '@/store'

export const getMatcher = (state: StoreState) => state.ui.recipe.matcher
export const getSelectedTagIds = (state: StoreState) => state.ui.recipe.selectedTagIds
export const getFormState = (state: StoreState) => state.ui.recipe.formState
