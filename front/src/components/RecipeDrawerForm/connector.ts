import { selectors as entitiesSelectors } from '@/store/entities/kitchen'
import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'
import { actions as recipeUiActions, selectors as recipeUiSelectors } from '@/store/ui/recipe'

export const useConnector = (recipeId?: string) => {
  const selectors = {
    creating: useAppSelector(featureSelectors.isFeatureFetching('createRecipe')),
    updating: useAppSelector(featureSelectors.isFeatureFetching('updateRecipe')),
    recipe: useAppSelector((state) =>
      recipeId ? entitiesSelectors.getRecipe(state, recipeId) : undefined,
    ),
    formState: useAppSelector(recipeUiSelectors.getFormState),
    tags: useAppSelector(entitiesSelectors.getRecipeTags),
  }

  const actions = {
    createRecipe: kitchenActions.createRecipe,
    updateRecipe: kitchenActions.updateRecipe,
    setFormState: recipeUiActions.setFormState,
  }

  return {
    actions,
    selectors,
  }
}
