import { combineReducers } from '@reduxjs/toolkit'

import { initialState as headerState, reducer as header } from './header'
import { initialState as recipeState, reducer as recipe } from './recipe'
import { initialState as themeState, reducer as theme } from './theme'

export const initialState = {
  header: headerState,
  recipe: recipeState,
  theme: themeState,
}

export type UiState = typeof initialState

export default combineReducers({
  header,
  recipe,
  theme,
} satisfies Record<keyof UiState, unknown>)
