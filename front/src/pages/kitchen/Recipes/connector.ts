import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'
import { selectors as recipeUiSelectors } from '@/store/ui/recipe'

export const useConnector = () => {
  const selectors = {
    loading: useAppSelector(featureSelectors.isFeatureFetching('getRecipes')),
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
