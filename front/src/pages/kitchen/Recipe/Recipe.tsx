import { Card, CardContent } from '@gnomo/uikit'
import { useParams } from '@tanstack/react-router'
import { useEffect } from 'react'

import { Page } from '@/components/Page'
import type { Recipe } from '@/domain'
import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'

export function Recipe() {
  const { recipeId } = useParams({ from: '/_kitchen/kitchen/recipes/$recipeId' })

  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector(recipeId)

  useEffect(() => {
    void dispatch(actions.getRecipe({ id: recipeId }))
  }, [dispatch, actions, recipeId])

  const { recipe, fetching } = selectors

  if (!recipe) {
    return null
  }

  return (
    <Page loading={fetching}>
      <Page.Title>{recipe.name}</Page.Title>
      <Page.Content className="flex flex-col gap-8">
        <div>
          <p className="text-lg font-bold">Descrição</p>
          <p>{recipe.description}</p>
        </div>
        <Card className="bg-primary/20">
          <CardContent className="grid grid-cols-2 grid-rows-2 gap-2 text-base">
            <div className="col-span-1">
              <p className="font-bold">Preparo:</p>
              {Number(recipe.prepTime)} minuto{Number(recipe.prepTime) > 1 ? 's' : ''}
            </div>
            <div className="col-span-1">
              <p className="font-bold">Cozimento:</p>
              {Number(recipe.cookTime)} minuto{Number(recipe.cookTime) > 1 ? 's' : ''}
            </div>
            <div className="col-span-1">
              <p className="font-bold">Total:</p>
              {Number(recipe.prepTime) + Number(recipe.cookTime)} minutos
            </div>
          </CardContent>
        </Card>
        <div className="flex flex-col gap-4">
          <p id="ingredients-label" className="font-bold text-lg">
            Ingredientes
          </p>
          <ul aria-labelledby="ingredients-label" className="list-disc pl-5">
            {recipe.ingredients.map((ingredient) => (
              <li key={ingredient.id}>{ingredient.description}</li>
            ))}
          </ul>
        </div>
        <div className="flex flex-col gap-4">
          <p id="directions-label" className="font-bold text-lg">
            Modo de preparo
          </p>
          <ul aria-labelledby="directions-label" className="flex flex-col gap-2">
            {recipe.directions.map((step, index) => (
              <li key={step.id} className="gap-2  items-start">
                <p id="instruction-label" className="font-bold">
                  Passo {index + 1}
                </p>
                <p aria-labelledby="instruction-label">{step.instruction}</p>
              </li>
            ))}
          </ul>
        </div>
      </Page.Content>
    </Page>
  )
}
