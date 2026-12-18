import { selectors as entitiesSelectors } from '@/store/entities/kitchen'
import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'
import { actions as recipeUiActions } from '@/store/ui/recipe'

export const useConnector = (recipeId: string) => {
  const selectors = {
    fetching: useAppSelector(featureSelectors.isFeatureFetching('getRecipe')),
    uploading: useAppSelector(featureSelectors.isFeatureFetching('updateRecipeImage')),
    recipe: useAppSelector((state) => entitiesSelectors.getRecipe(state, recipeId)),
  }

  const actions = {
    getRecipe: kitchenActions.getRecipe,
    uploadRecipeImage: kitchenActions.updateRecipeImage,
    setFormState: recipeUiActions.setFormState,
  }

  return {
    actions,
    selectors,
  }
}
