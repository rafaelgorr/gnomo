import { Button } from '@gnomo/uikit'
import { PlusIcon } from 'lucide-react'
import type React from 'react'

type StickyAddButtonProps = React.ComponentProps<typeof Button>

export function StickyAddButton(props: StickyAddButtonProps) {
  const { variant = 'outline', size = 'lg', children, ...buttonProps } = props
  return (
    <div className="sticky top-0 bg-card z-10 flex justify-end pb-4">
      <Button variant={variant} size={size} {...buttonProps}>
        <PlusIcon />
        {children}
      </Button>
    </div>
  )
}
