import { selectors as entitiesSelectors } from '@/store/entities/kitchen'
import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'

export const useConnector = () => {
  const selectors = {
    fetching: useAppSelector(featureSelectors.isFeatureFetching('getRecipeTags')),
    tags: useAppSelector(entitiesSelectors.getRecipeTags),
  }

  const actions = {
    getRecipeTags: kitchenActions.getRecipeTags,
  }

  return {
    actions,
    selectors,
  }
}
