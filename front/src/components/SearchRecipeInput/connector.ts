import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'
import { actions as recipeUiActions, selectors as recipeUiSelectors } from '@/store/ui/recipe'

export const useConnector = () => {
  const selectors = {
    searching: useAppSelector(featureSelectors.isFeatureFetching('searchRecipes')),
    matcher: useAppSelector(recipeUiSelectors.getMatcher),
  }

  const actions = {
    searchRecipes: kitchenActions.searchRecipes,
    setMatcher: recipeUiActions.setMatcher,
  }

  return {
    actions,
    selectors,
  }
}
