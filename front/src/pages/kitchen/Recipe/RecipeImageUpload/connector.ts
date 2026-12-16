import { kitchenActions, selectors as featureSelectors } from '@/store/feature/kitchen'
import { useAppSelector } from '@/store/hooks'

export const useConnector = () => {
  const selectors = {
    uploading: useAppSelector(featureSelectors.isFeatureFetching('uploadRecipeImage')),
  }

  const actions = {
    uploadRecipeImage: kitchenActions.uploadRecipeImage,
  }

  return {
    actions,
    selectors,
  }
}
