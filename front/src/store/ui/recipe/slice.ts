import { createSlice, type PayloadAction } from '@reduxjs/toolkit'

import type { RecipeTabItem } from '@/domain/kitchen/recipe/form'

type FormState = {
  open: boolean
  type: RecipeTabItem['type']
}

export interface State {
  matcher: string
  formState: FormState
}

export const initialState: State = {
  matcher: '',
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
  },
})

const { reducer, actions } = slice

export { actions, reducer }
