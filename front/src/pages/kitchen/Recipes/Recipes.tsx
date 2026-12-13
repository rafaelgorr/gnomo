import {
  Badge,
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemFooter,
  ItemTitle,
  Skeleton,
} from '@gnomo/uikit'
import { useNavigate } from '@tanstack/react-router'
import { ChevronRightIcon } from 'lucide-react'
import { useEffect } from 'react'

import { Page } from '@/components/Page'
import { RecipeFilters } from '@/components/RecipeFilters'
import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'

export function Recipes() {
  const navigate = useNavigate({ from: '/kitchen/recipes/' })

  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector()

  const { loading, recipes } = selectors

  useEffect(() => {
    void dispatch(actions.getRecipes())
  }, [dispatch, actions])

  const loadingSkelonts = Array.from({ length: 15 }, (_, index) => index).map((index) => (
    <Skeleton key={`skeleton-${index}`} className="w-full h-16.5" />
  ))

  return (
    <Page>
      <Page.Title>Cozinha do gnomo</Page.Title>
      <Page.Actions>
        <RecipeFilters />
      </Page.Actions>
      <Page.Content className="flex gap-2 flex-col overflow-x-hidden">
        {loading
          ? loadingSkelonts
          : recipes.map((recipe) => {
              return (
                <Item
                  key={recipe.id}
                  variant="outline"
                  className="bg-primary/25"
                  onClick={() =>
                    navigate({
                      to: '/kitchen/recipes/$recipeId',
                      params: { recipeId: recipe.id },
                    })
                  }
                >
                  <ItemContent>
                    <ItemTitle className="flex gap-1">{recipe.name}</ItemTitle>
                    <ItemDescription>{recipe.description}</ItemDescription>
                  </ItemContent>
                  <ItemActions>
                    <ChevronRightIcon />
                  </ItemActions>
                  <ItemFooter className="flex gap-1 justify-start max-w-[calc(100%-1.5rem)] overflow-x-auto">
                    {recipe.tags.map((tag) => (
                      <Badge key={tag.id}>{tag.label}</Badge>
                    ))}
                  </ItemFooter>
                </Item>
              )
            })}
      </Page.Content>
    </Page>
  )
}
