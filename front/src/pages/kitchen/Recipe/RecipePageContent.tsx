import { Button, Card, CardContent, CardHeader, CardTitle, Separator } from '@gnomo/uikit'
import { useParams } from '@tanstack/react-router'
import { CookingPotIcon, GroceriesIcon, PlusIcon, TimerIcon } from 'lucide-react'

import { Page } from '@/components/Page'
import type { Recipe } from '@/domain'
import { useAppDispatch } from '@/store/hooks'

import { CardIconBackground } from './CardIconBackground'
import { useConnector } from './connector'
import { RecipeImageUpload } from './RecipeImageUpload/RecipeImageUpload'

type RecipePageContentProps = {
  recipe?: Recipe
}

export function RecipePageContent(props: RecipePageContentProps) {
  const { recipe } = props

  const { recipeId } = useParams({ from: '/_kitchen/kitchen/recipes/$recipeId' })
  const dispatch = useAppDispatch()
  const { actions } = useConnector(recipeId)

  if (!recipe) {
    return null
  }

  return (
    <>
      <Page.Title>{recipe.name}</Page.Title>
      <Page.Content className="flex flex-col gap-4">
        <RecipeImageUpload recipe={recipe} />
        <div className="flex flex-col">
          <p className="min-h-8">{recipe.description}</p>
          <p className="text-xs text-accent-foreground self-end">
            Criado em{' '}
            {Temporal.Instant.from(recipe.createdAt).toLocaleString('pt-BR', {
              month: 'long',
              year: 'numeric',
            })}
          </p>
        </div>
        <Card className="bg-primary/50 relative pb-8">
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
          <CardIconBackground Icon={TimerIcon} />
        </Card>

        <Card className="bg-primary/50 pb-8">
          <CardHeader className="flex gap-2 items-center">
            <GroceriesIcon className="size-4" />
            <CardTitle id="ingredients-label" className="font-bold text-lg">
              Ingredientes
            </CardTitle>
            <Button
              className="shadow-[0px_2px_2px_0px] shadow-primary ml-auto"
              size="icon-xs"
              variant="secondary"
              onClick={() => dispatch(actions.setFormState({ open: true, type: 'ingredients' }))}
            >
              <PlusIcon />
            </Button>
          </CardHeader>
          <CardContent className="z-10">
            <ul aria-labelledby="ingredients-label" className="list-disc space-y-1 pl-5">
              {recipe.ingredients.map((ingredient) => (
                <li key={ingredient.id}>{ingredient.description}</li>
              ))}
            </ul>
          </CardContent>
        </Card>
        <Card className="bg-primary/50 pb-8">
          <CardHeader className="flex gap-2 items-center">
            <CookingPotIcon className="size-4" />
            <CardTitle id="directions-label" className="font-bold text-lg">
              Modo de preparo
            </CardTitle>
            <Button
              className="shadow-[0px_2px_2px_0px] shadow-primary ml-auto"
              size="icon-xs"
              variant="secondary"
              onClick={() => dispatch(actions.setFormState({ open: true, type: 'directions' }))}
            >
              <PlusIcon />
            </Button>
          </CardHeader>
          <CardContent className="z-10 px-0">
            <ul aria-labelledby="directions-label" className="flex pl-1 pb-4 flex-col gap-2">
              {recipe.directions.map((step, index) => (
                <li key={step.id}>
                  <div className="flex items-start gap-4 px-[--card-spacing]">
                    <p
                      id="instruction-label"
                      className="bg-secondary shadow-[0px_2px_2px_0px] shadow-primary font-bold text-sm p-1 mt-1 size-6 flex items-center justify-center border rounded-full"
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
          </CardContent>
        </Card>
      </Page.Content>
    </>
  )
}
