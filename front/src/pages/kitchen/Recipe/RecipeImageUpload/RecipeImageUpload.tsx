import { Field, Input, toast } from '@gnomo/uikit'
import { ImageUpIcon, XIcon } from 'lucide-react'
import React, { useState } from 'react'
import { type FileRejection, useDropzone } from 'react-dropzone'

import { Loading } from '@/components/Page/Loading'
import type { Recipe } from '@/domain'
import { useAppDispatch } from '@/store/hooks'
import { compressImage } from '@/utils/browserImageCompression'

import { useConnector } from './connector'

type RecipeImageUploadProps = {
  recipe: Recipe
}

export function RecipeImageUpload(props: RecipeImageUploadProps) {
  const { recipe } = props

  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector()

  const { loading } = selectors

  const [src, setSrc] = useState<string | null>(recipe.imageUrl)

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

  return (
    <Field>
      <div {...getRootProps()} className="w-full h-64 border rounded-lg p-0 overflow-hidden">
        <Input {...getInputProps()} />
        {src !== null ? (
          <div className="relative h-full flex justify-center items-center">
            {loading ? <Loading /> : <img src={src} className="h-full w-auto" />}
            <XIcon className="absolute top-2 right-2 z-10" onClick={handleDelete} />
          </div>
        ) : (
          <div className="size-full relative flex flex-col gap-4 justify-center items-center">
            <ImageUpIcon className="size-24" />
            <p className="text-xl font-bold">Carregar foto da receita</p>
          </div>
        )}
      </div>
    </Field>
  )
}
