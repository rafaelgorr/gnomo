import { Badge } from '@gnomo/uikit'

import type { RecipeTag } from '@/domain'
import type { State as UiRecipeState } from '@/store/ui/recipe'

type RecipeTagFilterProps = {
  tags: RecipeTag[]
  selectedTagIds: UiRecipeState['selectedTagIds']
  onSelectTag: (id: string) => void
}

export function RecipeTagFilter(props: RecipeTagFilterProps) {
  const { tags, selectedTagIds, onSelectTag } = props
  return (
    <div className="flex gap-1 flex-wrap mt-2">
      {tags.map((tag) => (
        <Badge
          variant={selectedTagIds[tag.id] ? 'default' : 'outline'}
          onClick={() => onSelectTag(tag.id)}
          key={tag.id}
        >
          {tag.label}
        </Badge>
      ))}
    </div>
  )
}
