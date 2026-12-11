import { createSelector } from '@reduxjs/toolkit'

import { selectors as entitiesSelectors } from '@/store/entities/kitchen'
import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'
import { selectors as recipeUiSelectors } from '@/store/ui/recipe'
import { getMatchedIndex } from '@/utils/matchedRecipes'

const matchedRecipesSelector = createSelector(
  [
    recipeUiSelectors.getMatcher,
    recipeUiSelectors.getCheckedTagIds,
    entitiesSelectors.getMatchedRecipes,
    entitiesSelectors.getRecipes,
  ],
  (matcher, selectedTagIds, matchedRecipeIds, recipes) => {
    const index = getMatchedIndex({ matcher, tagIds: selectedTagIds })
    const matcherRecipeIds = matchedRecipeIds[index] || []
    if (index.length > 0) {
      return recipes.filter((recipe) => matcherRecipeIds.includes(recipe.id))
    }
    return recipes
  },
)

export const useConnector = () => {
  const selectors = {
    loading: useAppSelector(featureSelectors.isFeatureFetching('getRecipes')),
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
