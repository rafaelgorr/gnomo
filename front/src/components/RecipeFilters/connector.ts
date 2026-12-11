import { selectors as entitiesSelectors } from '@/store/entities/kitchen'
import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'
import { actions as recipeUiActions, selectors as recipeUiSelectors } from '@/store/ui/recipe'

export const useConnector = () => {
  const selectors = {
    searching: useAppSelector(featureSelectors.isFeatureFetching('searchRecipes')),
    matcher: useAppSelector(recipeUiSelectors.getMatcher),
    selectedTagIds: useAppSelector(recipeUiSelectors.getSelectedTagIds),
    checkedTagIds: useAppSelector(recipeUiSelectors.getCheckedTagIds),
    checkedTagIdsLenght: useAppSelector(recipeUiSelectors.getCheckedTagIdsLenght),
    tags: useAppSelector(entitiesSelectors.getRecipeTags),
  }

  const actions = {
    searchRecipes: kitchenActions.searchRecipes,
    setMatcher: recipeUiActions.setMatcher,
    toggleTag: recipeUiActions.toggleTag,
    getRecipeTags: kitchenActions.getRecipeTags,
  }

  return {
    actions,
    selectors,
  }
}
