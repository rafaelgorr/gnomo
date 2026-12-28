import {
  Button,
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
  Spinner,
} from '@gnomo/uikit'
import { SearchIcon, TagIcon, XIcon } from 'lucide-react'
import { useEffect } from 'react'
import { useDebounce } from 'use-debounce'

import type { SearchRecipes } from '@/api'
import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'
import { RecipeTagFilter } from './RecipeTagFilter'

export function RecipeFilters() {
  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector()

  const { matcher, searching, tags, selectedTagIds, checkedTagIds, checkedTagIdsLenght } = selectors

  const [debounced] = useDebounce(matcher, 250)
  useEffect(() => {
    const queryParams: SearchRecipes['input'] = {}
    if (debounced.length >= 3) {
      queryParams.matcher = debounced
    }

    if (checkedTagIds.length > 0) {
      queryParams.tagIds = checkedTagIds
    }

    if (Object.keys(queryParams).length > 0) {
      void dispatch(actions.searchRecipes(queryParams))
    }
  }, [debounced, actions, dispatch, checkedTagIds])

  const handleSelectTag = (id: string) => {
    void dispatch(actions.toggleTag(id))
  }

  return (
    <Collapsible>
      <div className="flex gap-2">
        <InputGroup>
          <InputGroupInput
            placeholder="Procurar uma receita..."
            value={matcher}
            onChange={(evt) => dispatch(actions.setMatcher(evt.target.value))}
          />
          <InputGroupAddon>
            <SearchIcon />
          </InputGroupAddon>
          {searching && matcher.length > 0 ? (
            <InputGroupAddon align="inline-end">
              <Spinner />
            </InputGroupAddon>
          ) : null}
          {matcher.length > 0 ? (
            <InputGroupAddon align="inline-end" onClick={() => dispatch(actions.setMatcher(''))}>
              <XIcon />
            </InputGroupAddon>
          ) : null}
        </InputGroup>
        <CollapsibleTrigger
          render={
            <Button variant="outline" size="icon" className="relative mr-2 text-xs">
              <TagIcon />
              <span className="rounded-full size-4 text-xs bg-primary absolute -right-2 text-white -top-2 z-10">
                {searching && matcher.length === 0 ? <Spinner /> : checkedTagIdsLenght}
              </span>
            </Button>
          }
        />
      </div>
      <CollapsibleContent>
        <RecipeTagFilter
          tags={tags}
          selectedTagIds={selectedTagIds}
          onSelectTag={handleSelectTag}
        />
      </CollapsibleContent>
    </Collapsible>
  )
}
