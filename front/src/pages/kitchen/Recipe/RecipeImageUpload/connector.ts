import { createSelector } from '@reduxjs/toolkit'

import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'

const isLoadingSelector = createSelector(
  [
    featureSelectors.isFeatureFetching('updateRecipeImage'),
    featureSelectors.isFeatureFetching('generateRecipeImage'),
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
    generateRecipeImage: kitchenActions.generateRecipeImage,
    deleteRecipeImage: kitchenActions.deleteRecipeImage,
  }

  return {
    actions,
    selectors,
  }
}
