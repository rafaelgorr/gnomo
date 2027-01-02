import { selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'
import { actions as recipeUiActions } from '@/store/ui/recipe'

export const useConnector = () => {
  const selectors = {
    fetching: useAppSelector(featureSelectors.isFeatureFetching('getRecipe')),
  }

  const actions = {
    setFormState: recipeUiActions.setFormState,
  }

  return {
    actions,
    selectors,
  }
}
