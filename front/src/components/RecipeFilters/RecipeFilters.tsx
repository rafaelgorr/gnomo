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
import { SearchIcon, TagIcon } from 'lucide-react'
import { useEffect } from 'react'
import { useDebounce } from 'use-debounce'

import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'
import { RecipeTagFilter } from './RecipeTagFilter'

export function RecipeFilters() {
  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector()

  const { matcher, searching, tags, selectedTagIds, checkedTagIdsLenght } = selectors

  const [debounced] = useDebounce(matcher, 500)
  useEffect(() => {
    if (debounced.length >= 3) {
      void dispatch(actions.searchRecipes({ matcher: debounced }))
    }
  }, [debounced, actions, dispatch])

  const handleSelectTag = (id: string) => {
    void dispatch(actions.toggleTag(id))
  }

  return (
    <div className="flex flex-col gap-2">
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
            {searching ? (
              <InputGroupAddon align="inline-end">
                <Spinner />
              </InputGroupAddon>
            ) : null}
          </InputGroup>
          <CollapsibleTrigger
            render={
              <Button variant="outline" size="icon" className="relative mr-2 text-xs">
                <TagIcon />
                <span className="rounded-full size-4 text-xs bg-primary absolute -right-2 text-white -top-2 z-10">
                  {checkedTagIdsLenght}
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
    </div>
  )
}
