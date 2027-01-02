import { useParams } from '@tanstack/react-router'
import type React from 'react'
import { createContext } from 'react'

import { Page } from '@/components/Page'
import type { Recipe } from '@/domain'

import { useConnector } from '../connector'
import { DirectionsCard } from '../RecipePageContent/DirectionsCard'
import { IngredientsCard } from '../RecipePageContent/IngredientsCard'
import { RecipeInfo } from './RecipeInfo'
import { TimesCard } from './TimesCard'

type RecipePageContentProps = {
  children: React.ReactNode
}

export const RecipePageContentContext = createContext<{ recipe: Recipe }>({} as { recipe: Recipe })

export function RecipePageContent(props: RecipePageContentProps) {
  const { children } = props

  const { recipeId } = useParams({ from: '/_kitchen/kitchen/recipes/$recipeId' })
  const { selectors } = useConnector(recipeId)

  const { recipe } = selectors

  if (!recipe) {
    return null
  }

  return (
    <>
      <Page.Title>{recipe.name}</Page.Title>
      <RecipePageContentContext value={{ recipe }}>
        <Page.Content className="flex flex-col gap-4">{children}</Page.Content>
      </RecipePageContentContext>
    </>
  )
}

RecipePageContent.Info = RecipeInfo
RecipePageContent.TimesCard = TimesCard
RecipePageContent.IngredientsCard = IngredientsCard
RecipePageContent.DirectionsCard = DirectionsCard
