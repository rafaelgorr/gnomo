import { Spinner } from '@gnomo/uikit'
import { Outlet } from '@tanstack/react-router'
import { useEffect } from 'react'

import { RecipeActionButtons } from '@/components/RecipeActionButtons'
import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'

export function KitchenLayout() {
  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector()

  useEffect(() => {
    void dispatch(actions.getRecipeTags())
  }, [dispatch, actions])

  return (
    <div className="w-full h-full relative flex flex-col">
      {selectors.fetching ? (
        <div className="flex-1 flex justify-center items-center">
          <Spinner />
        </div>
      ) : (
        <div className="flex-1 mb-4 overflow-hidden">
          <Outlet />
        </div>
      )}
      <div className="z-10 h-4 flex mb-2 items-center justify-center">
        <RecipeActionButtons />
      </div>
    </div>
  )
}
