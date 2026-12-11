import { match, P } from 'ts-pattern'

import type { SearchRecipes } from '@/api'

export const getMatchedIndex = (arg: SearchRecipes['input']) =>
  match(arg)
    .with(
      {
        matcher: P.string.minLength(1),
        tagIds: [P.string, ...P.array(P.string)],
      },
      ({ matcher, tagIds }) => {
        const sortedTagIds = [...tagIds]
        sortedTagIds.sort()
        return [matcher, ...sortedTagIds.map((id) => id)]
      },
    )
    .with({ matcher: P.string.minLength(1) }, ({ matcher }) => [matcher])
    .with({ tagIds: [P.string, ...P.array(P.string)] }, ({ tagIds }) => {
      const sortedTagIds = [...tagIds]
      sortedTagIds.sort()
      return [...sortedTagIds.map((id) => id)]
    })
    .otherwise(() => [])
    .join('_')
