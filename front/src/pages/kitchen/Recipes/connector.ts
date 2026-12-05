import { createSelector } from '@reduxjs/toolkit'

import { selectors as entitiesSelectors } from '@/store/entities/kitchen'
import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'
import { selectors as recipeUiSelectors } from '@/store/ui/recipe'

const matchedRecipesSelector = createSelector(
  [recipeUiSelectors.getMatcher, entitiesSelectors.getMatchedRecipes, entitiesSelectors.getRecipes],
  (matcher, matchedRecipeIds, recipes) => {
    const matcherRecipeIds = matchedRecipeIds[matcher] || []
    if (matcherRecipeIds.length > 0) {
      return recipes.filter((recipe) => matcherRecipeIds.includes(recipe.id))
    }
    return recipes
  },
)

export const useConnector = () => {
  const selectors = {
    fetching: useAppSelector(featureSelectors.isFeatureFetching('getRecipes')),
    recipes: useAppSelector(matchedRecipesSelector),
  }

  const actions = {
    getRecipes: kitchenActions.getRecipes,
  }

  return {
    actions,
    selectors,
  }
}
