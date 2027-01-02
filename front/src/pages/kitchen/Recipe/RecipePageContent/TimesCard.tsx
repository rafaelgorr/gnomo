import { Card, CardContent } from '@gnomo/uikit'
import { TimerIcon } from 'lucide-react'
import { use } from 'react'

import { RecipePageContentContext } from './RecipePageContent'

export function TimesCard() {
  const { recipe } = use(RecipePageContentContext)

  return (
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
      <TimerIcon className="w-full h-full opacity-15 top-0 bottom-0 left-0 right-0 absolute text-background" />
    </Card>
  )
}
