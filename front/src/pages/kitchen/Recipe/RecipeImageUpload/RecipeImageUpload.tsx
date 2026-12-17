import { Field, Input, toast } from '@gnomo/uikit'
import { ImageUpIcon, XIcon } from 'lucide-react'
import { useState } from 'react'
import { type FileRejection, useDropzone } from 'react-dropzone'

import { Loading } from '@/components/Page/Loading'
import type { Recipe } from '@/domain'
import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'

type RecipeImageUploadProps = {
  recipe: Recipe
}

export function RecipeImageUpload(props: RecipeImageUploadProps) {
  const { recipe } = props

  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector()

  const { uploading } = selectors

  const [src, setSrc] = useState<string | null>(recipe.imageUrl)

  const handleDrop = (acceptedFiles: File[], rejections: FileRejection[]) => {
    if (rejections.length > 0) {
      toast.add({
        title: 'Erro ao carregar foto da receita',
        description: 'Foto deve ter até 3mb e nos formatos: png, jpg ou jpeg',
      })
      return
    }

    if (acceptedFiles[0]) {
      void dispatch(actions.uploadRecipeImage({ id: recipe.id, file: acceptedFiles[0] }))
        .unwrap()
        .then(({ url }) => setSrc(url))
    }
  }
  const { getRootProps, getInputProps } = useDropzone({
    onDrop: handleDrop,
    maxFiles: 1,
    maxSize: 3 * 1024 * 1024,
    accept: {
      'image/png': ['.png'],
      'image/jpeg': ['.jpg', '.jpeg'],
    },
  })

  return (
    <Field>
      <div {...getRootProps()} className="w-full h-64 border rounded-lg p-0">
        <Input {...getInputProps()} />
        {src !== null ? (
          <div className="relative h-full flex justify-center items-center">
            {uploading ? <Loading /> : <img src={src} />}
            <XIcon
              className="absolute top-2 right-2 z-10"
              onClick={(evt) => {
                evt.stopPropagation()
                setSrc(null)
              }}
            />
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
