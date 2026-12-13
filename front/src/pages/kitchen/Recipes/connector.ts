import { createSelector } from '@reduxjs/toolkit'

import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'
import { selectors as recipeUiSelectors } from '@/store/ui/recipe'

const isLoadingSelector = createSelector(
  [
    featureSelectors.isFeatureFetching('getRecipes'),
    featureSelectors.isFeatureFetching('searchRecipes'),
  ],
  (fetching, searching) => fetching || searching,
)

export const useConnector = () => {
  const selectors = {
    loading: useAppSelector(isLoadingSelector),
    recipes: useAppSelector(recipeUiSelectors.getMatchedRecipes),
  }

  const actions = {
    getRecipes: kitchenActions.getRecipes,
  }

  return {
    actions,
    selectors,
  }
}
