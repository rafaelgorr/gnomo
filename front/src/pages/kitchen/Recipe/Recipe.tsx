import { Button, Card, CardContent, Separator } from '@gnomo/uikit'
import { useParams } from '@tanstack/react-router'
import { PlusIcon, TimerIcon } from 'lucide-react'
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
        <Card className="bg-primary/20 relative pb-8">
          <CardContent className="z-10 grid grid-cols-2 grid-rows-2 gap-2 text-base">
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
          <TimerIcon className="z-0 w-full h-full opacity-30 top-0 bottom-0 left-0 right-0 absolute text-background" />
        </Card>
        <p className="text-base">{recipe.description}</p>
        <div className="flex flex-col gap-4">
          <div className="flex gap-2 items-center">
            <p id="ingredients-label" className="font-bold text-lg">
              Ingredientes
            </p>
            <Button
              className="shadow-[0px_2px_2px_0px] shadow-primary"
              size="icon-xs"
              variant="outline"
              onClick={() => dispatch(actions.setFormState({ open: true, type: 'ingredients' }))}
            >
              <PlusIcon />
            </Button>
          </div>
          <ul aria-labelledby="ingredients-label" className="list-disc pl-5">
            {recipe.ingredients.map((ingredient) => (
              <li key={ingredient.id}>{ingredient.description}</li>
            ))}
          </ul>
        </div>
        <div className="flex flex-col gap-4">
          <div className="flex gap-2 items-center">
            <p id="directions-label" className="font-bold text-lg">
              Modo de preparo
            </p>
            <Button
              className="shadow-[0px_2px_2px_0px] shadow-primary"
              size="icon-xs"
              variant="outline"
              onClick={() => dispatch(actions.setFormState({ open: true, type: 'directions' }))}
            >
              <PlusIcon />
            </Button>
          </div>
          <ul aria-labelledby="directions-label" className="flex pl-1 pb-4 flex-col gap-2">
            {recipe.directions.map((step, index) => (
              <li key={step.id}>
                <div className="flex items-start gap-4">
                  <p
                    id="instruction-label"
                    className="shadow-[0px_2px_2px_0px] shadow-primary font-bold text-sm p-1 mt-1 size-6 flex items-center justify-center border rounded-full bg-secondary"
                  >
                    {index + 1}
                  </p>
                  <p aria-labelledby="instruction-label" className="flex-1">
                    {step.instruction}
                  </p>
                </div>
                {index !== recipe.directions.length - 1 ? <Separator className="my-4" /> : null}
              </li>
            ))}
          </ul>
        </div>
      </Page.Content>
    </Page>
  )
}
