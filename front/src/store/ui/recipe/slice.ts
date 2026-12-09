import { createSlice, type PayloadAction } from '@reduxjs/toolkit'

import type { RecipeTabItem } from '@/domain/kitchen/recipe/form'

type FormState = {
  open: boolean
  type: RecipeTabItem['type']
}

export interface State {
  matcher: string
  selectedTagIds: Record<string, boolean>
  formState: FormState
}

export const initialState: State = {
  matcher: '',
  selectedTagIds: {},
  formState: { open: false, type: 'recipe-data' },
}

export const slice = createSlice({
  name: 'ui/recipe',
  initialState,
  reducers: {
    setFormState: (state, action: PayloadAction<FormState>) => {
      state.formState = action.payload
    },
    setMatcher: (state, action: PayloadAction<string>) => {
      state.matcher = action.payload
    },
    toggleTag: (state, action: PayloadAction<string>) => {
      state.selectedTagIds[action.payload] = !state.selectedTagIds[action.payload]
    },
  },
})

const { reducer, actions } = slice

export { actions, reducer }
