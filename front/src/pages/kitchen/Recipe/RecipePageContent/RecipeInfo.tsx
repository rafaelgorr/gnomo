import { use } from 'react'

import { RecipeImageUpload } from './RecipeImageUpload'
import { RecipePageContentContext } from './RecipePageContent'

export function RecipeInfo() {
  const { recipe } = use(RecipePageContentContext)

  return (
    <>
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
    </>
  )
}
