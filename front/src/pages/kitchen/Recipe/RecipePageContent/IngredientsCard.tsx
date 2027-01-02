import { Button, Card, CardContent, CardHeader, CardTitle } from '@gnomo/uikit'
import { GroceriesIcon, PlusIcon } from 'lucide-react'
import { use } from 'react'

import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'
import { RecipePageContentContext } from './RecipePageContent'

export function IngredientsCard() {
  const { recipe } = use(RecipePageContentContext)

  const dispatch = useAppDispatch()
  const { actions } = useConnector()

  return (
    <Card className="bg-primary/50 pb-8">
      <CardHeader className="flex gap-2 items-center">
        <GroceriesIcon className="size-4" />
        <CardTitle id="ingredients-label" className="font-bold text-lg">
          Ingredientes
        </CardTitle>
        <Button
          className="elevate ml-auto"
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
  )
}
