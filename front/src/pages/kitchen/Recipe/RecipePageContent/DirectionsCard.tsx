import { Button, Card, CardContent, CardHeader, CardTitle, Separator } from '@gnomo/uikit'
import { CookingPotIcon, PlusIcon } from 'lucide-react'
import { use } from 'react'

import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'
import { RecipePageContentContext } from './RecipePageContent'

export function DirectionsCard() {
  const { recipe } = use(RecipePageContentContext)

  const dispatch = useAppDispatch()
  const { actions } = useConnector()

  return (
    <Card className="bg-primary/50 pb-8">
      <CardHeader className="flex gap-2 items-center">
        <CookingPotIcon className="size-4" />
        <CardTitle id="directions-label" className="font-bold text-lg">
          Modo de preparo
        </CardTitle>
        <Button
          className="elevate ml-auto"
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
              <div className="flex items-start gap-4 px-(--card-spacing)">
                <p
                  id="instruction-label"
                  className="bg-secondary elevate font-bold text-sm p-1 mt-1 size-6 flex items-center justify-center border rounded-full"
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
  )
}
