import { createSelector } from '@reduxjs/toolkit'

import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'

const isLoadingSelector = createSelector(
  [
    featureSelectors.isFeatureFetching('updateRecipeImage'),
    featureSelectors.isFeatureFetching('deleteRecipeImage'),
  ],
  (uploading, deleting) => uploading || deleting,
)

export const useConnector = () => {
  const selectors = {
    loading: useAppSelector(isLoadingSelector),
  }

  const actions = {
    uploadRecipeImage: kitchenActions.updateRecipeImage,
    deleteRecipeImage: kitchenActions.deleteRecipeImage,
  }

  return {
    actions,
    selectors,
  }
}
