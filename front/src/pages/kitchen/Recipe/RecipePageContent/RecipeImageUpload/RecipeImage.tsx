import { cn, Skeleton } from '@gnomo/uikit'
import { XIcon } from 'lucide-react'
import { motion } from 'motion/react'
import React, { useState } from 'react'

import { useConnector } from './connector'

type RecipeImageProps = {
  src: string
  onDelete: React.ComponentProps<'svg'>['onClick']
  aspectRatio?: number
}

export function RecipeImage(props: RecipeImageProps) {
  const { onDelete, src, aspectRatio } = props
  const { selectors } = useConnector()

  const { loading } = selectors

  const [status, setStatus] = useState<'loading' | 'loaded' | 'error'>('loading')

  const isLoading = loading || status === 'loading'
  return (
    <div
      className={cn(
        'relative h-full flex justify-center items-center',
        status === 'loading' ? 'w-full' : '',
      )}
    >
      {isLoading ? <Skeleton className="absolute top-0 bottom-0 right-0 left-0" /> : null}
      <motion.img
        src={src}
        className={isLoading ? 'w-full h-full' : 'max-h-full max-w-full w-auto'}
        style={{ aspectRatio: status === 'loading' ? aspectRatio : 'auto' }}
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        transition={{ duration: 1 }}
        onLoad={() => setStatus('loaded')}
      />
      <XIcon className="absolute top-2 right-2 z-10" onClick={onDelete} />
    </div>
  )
}
