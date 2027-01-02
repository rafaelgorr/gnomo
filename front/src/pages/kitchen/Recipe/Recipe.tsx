import { useNavigate, useParams } from '@tanstack/react-router'
import { useEffect } from 'react'

import { Page } from '@/components/Page'
import type { Recipe } from '@/domain'
import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'
import { RecipePageContent } from './RecipePageContent/RecipePageContent'

export function Recipe() {
  const navigate = useNavigate({ from: '/kitchen/recipes/$recipeId' })
  const { recipeId } = useParams({ from: '/_kitchen/kitchen/recipes/$recipeId' })

  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector(recipeId)

  useEffect(() => {
    void dispatch(actions.getRecipe({ id: recipeId }))
      .unwrap()
      .catch(() => navigate({ to: '/kitchen/recipes' }))
  }, [dispatch, actions, recipeId, navigate])

  const { fetching } = selectors

  return (
    <Page loading={fetching}>
      <RecipePageContent>
        <RecipePageContent.Info />
        <RecipePageContent.TimesCard />
        <RecipePageContent.IngredientsCard />
        <RecipePageContent.DirectionsCard />
      </RecipePageContent>
    </Page>
  )
}
