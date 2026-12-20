import { cn, Skeleton } from '@gnomo/uikit'
import { XIcon } from 'lucide-react'
import React, { useState } from 'react'

type RecipeImageProps = {
  src: string
  onDelete: React.ComponentProps<'svg'>['onClick']
}

export function RecipeImage(props: RecipeImageProps) {
  const { onDelete, src } = props
  const [status, setStatus] = useState<'loading' | 'loaded' | 'error'>('loading')

  return (
    <div
      className={cn(
        'relative h-full flex justify-center items-center',
        status === 'loading' ? 'w-full' : '',
      )}
    >
      {status === 'loading' ? (
        <Skeleton className="absolute top-0 bottom-0 right-0 left-0" />
      ) : null}
      <img
        src={src}
        className={status === 'loading' ? 'h-full w-full' : 'max-h-full max-w-full w-auto'}
        onLoad={() => setStatus('loaded')}
      />
      <XIcon className="absolute top-2 right-2 z-10" onClick={onDelete} />
    </div>
  )
}
