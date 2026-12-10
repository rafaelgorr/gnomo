import type { Recipe, RecipeTag } from '@/domain'

import type { RecipeSchema } from './schema'

export const mapRecipeToFormValues = (recipe: Recipe, tags: RecipeTag[]): RecipeSchema => ({
  ...recipe,
  tags: tags.reduce(
    (schemaTags, tag) => {
      schemaTags[tag.id] = recipe.tags.findIndex((recipeTag) => recipeTag.id === tag.id) !== -1
      return schemaTags
    },
    {} as RecipeSchema['tags'],
  ),
})
