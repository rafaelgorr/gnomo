import { cn, Field, Input, Skeleton, toast } from '@gnomo/uikit'
import { ImageUpIcon, SquareSparklesIcon } from 'lucide-react'
import { motion } from 'motion/react'
import React, { useState } from 'react'
import { type FileRejection, useDropzone } from 'react-dropzone'
import { match, P } from 'ts-pattern'

import gnomeLoading from '@/assets/gnome_loading.png'
import type { Recipe } from '@/domain'
import { useAppDispatch } from '@/store/hooks'
import { compressImage } from '@/utils/browserImageCompression'

import { useConnector } from './connector'
import { RecipeImage } from './RecipeImage'

type RecipeImageUploadProps = {
  recipe: Recipe
}

export function RecipeImageUpload(props: RecipeImageUploadProps) {
  const { recipe } = props

  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector()

  const { loading, generating } = selectors
  const [src, setSrc] = useState<string | null>(recipe.imageUrl)
  const [aspectRatio, setAspectRatio] = useState<number | undefined>(undefined)

  const handleDrop = async (acceptedFiles: File[], rejections: FileRejection[]) => {
    if (rejections.length > 0) {
      toast.add({
        title: 'Erro ao carregar foto da receita',
        description: 'Foto deve ter até 3mb e nos formatos: png, jpg ou jpeg',
      })
      return
    }

    const file = acceptedFiles[0]
    if (file) {
      const toastId = toast.add({
        type: 'loading',
        title: (
          <div className="flex gap-2 items-center">
            <p>Carregando imagem...</p>
          </div>
        ),
      })
      const bitmap = await createImageBitmap(file)
      setAspectRatio(bitmap.width / bitmap.height)
      bitmap.close()
      const compressed = await compressImage(file)
      toast.close(toastId)

      void dispatch(actions.uploadRecipeImage({ id: recipe.id, file: compressed }))
        .unwrap()
        .then(({ url }) => setSrc(url))
    }
  }

  const { getRootProps, getInputProps } = useDropzone({
    onDrop: handleDrop,
    maxFiles: 1,
    maxSize: 30 * 1024 * 1024,
    accept: {
      'image/png': ['.png'],
      'image/jpeg': ['.jpg', '.jpeg'],
    },
  })

  const handleDelete: React.ComponentProps<'svg'>['onClick'] = (evt) => {
    evt.stopPropagation()

    void dispatch(actions.deleteRecipeImage({ id: recipe.id }))
      .unwrap()
      .then(() => setSrc(null))
  }

  const handleGenerateRecipeImage: React.ComponentProps<'svg'>['onClick'] = (evt) => {
    evt.stopPropagation()
    setAspectRatio(1)
    void dispatch(actions.generateRecipeImage({ id: recipe.id }))
      .unwrap()
      .then(({ url }) => setSrc(url))
  }

  return (
    <Field>
      <div className="w-full flex justify-center">
        <div
          {...getRootProps()}
          className={cn(
            'flex justify-center items-center h-64 border rounded-lg p-0 overflow-hidden w-full',
            src !== null && !loading ? 'w-fit' : 'w-full',
            generating ? 'w-auto' : '',
          )}
        >
          <Input {...getInputProps()} />
          {match({ src, loading, generating })
            .with({ loading: true }, () => <Skeleton className="size-full" />)
            .with({ generating: true }, () => (
              <motion.img
                src={gnomeLoading}
                className="h-full w-auto aspect-auto"
                animate={{ opacity: [0.3, 0.6, 0.3] }}
                transition={{ duration: 1.5, repeat: Infinity, ease: 'linear' }}
              />
            ))
            .with({ src: P.string }, ({ src }) => (
              <RecipeImage src={src} onDelete={handleDelete} aspectRatio={aspectRatio} />
            ))
            .with({ src: null }, () => (
              <div className="size-full relative flex flex-col gap-4 justify-center items-center">
                <ImageUpIcon className="size-24" />
                <p className="text-xl font-bold">Carregar foto da receita</p>
                <SquareSparklesIcon
                  className="absolute bottom-2 right-2"
                  onClick={handleGenerateRecipeImage}
                />
              </div>
            ))
            .exhaustive()}
        </div>
      </div>
    </Field>
  )
}
