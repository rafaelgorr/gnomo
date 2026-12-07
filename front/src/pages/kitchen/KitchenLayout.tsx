import { Outlet } from '@tanstack/react-router'

import { RecipeActionButtons } from '@/components/RecipeActionButtons'

export function KitchenLayout() {
  return (
    <div className="w-full h-full relative flex flex-col">
      <div className="mb-4 overflow-hidden">
        <Outlet />
      </div>
      <div className="z-10 h-4 flex mb-2 items-center justify-center">
        <RecipeActionButtons />
      </div>
    </div>
  )
}
