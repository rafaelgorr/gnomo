import { InputGroup, InputGroupAddon, InputGroupInput, Spinner } from '@gnomo/uikit'
import { SearchIcon } from 'lucide-react'
import { useEffect } from 'react'
import { useDebounce } from 'use-debounce'

import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'
import { RecipeTagFilter } from './RecipeTagFilter'

export function RecipeFilters() {
  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector()

  const { matcher, searching, tags, selectedTagIds } = selectors

  const [debounced] = useDebounce(matcher, 500)
  useEffect(() => {
    if (debounced.length >= 3) {
      void dispatch(actions.searchRecipes({ matcher: debounced }))
    }
  }, [debounced, actions, dispatch])

  useEffect(() => {
    void dispatch(actions.getRecipeTags())
  }, [dispatch, actions])

  const handleSelectTag = (id: string) => {
    void dispatch(actions.toggleTag(id))
  }

  return (
    <div className="flex flex-col gap-2">
      <InputGroup>
        <InputGroupInput
          placeholder="Procurar uma receita..."
          value={matcher}
          onChange={(evt) => dispatch(actions.setMatcher(evt.target.value))}
        />
        <InputGroupAddon>
          <SearchIcon />
        </InputGroupAddon>
        {searching ? (
          <InputGroupAddon align="inline-end">
            <Spinner />
          </InputGroupAddon>
        ) : null}
      </InputGroup>
      <RecipeTagFilter tags={tags} selectedTagIds={selectedTagIds} onSelectTag={handleSelectTag} />
    </div>
  )
}
