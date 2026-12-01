import type { StoreState } from '@/store'

export const getFormState = (state: StoreState) => state.ui.recipe.formState
