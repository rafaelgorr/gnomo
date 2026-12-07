import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
  Button,
  Spinner,
} from '@gnomo/uikit'
import { useNavigate, useParams } from '@tanstack/react-router'
import { TrashIcon } from 'lucide-react'
import { useState } from 'react'

import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'

export function DeleteAlertDialog() {
  const navigate = useNavigate({ from: '/kitchen/recipes/$recipeId' })
  const { recipeId } = useParams({ from: '/_kitchen/kitchen/recipes/$recipeId' })

  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector(recipeId)
  const { recipe, deleting } = selectors

  const [open, setOpen] = useState(false)

  if (!recipe) {
    return null
  }

  const handleDeleteRecipe = () => {
    void dispatch(actions.deleteRecipe({ id: recipe.id })).then(() => {
      setOpen(false)
      void navigate({ to: '/kitchen/recipes' })
    })
  }

  return (
    <AlertDialog open={open} onOpenChange={setOpen}>
      <AlertDialogTrigger
        render={
          <Button variant="tertiary" className="size-10">
            <TrashIcon className="size-5" />
          </Button>
        }
      />
      <AlertDialogContent size="sm">
        <AlertDialogHeader>
          <AlertDialogTitle>Remover receita</AlertDialogTitle>
          <AlertDialogDescription>
            Você realmente quer remover a receita "<b>{recipe.name}</b>"?
          </AlertDialogDescription>
        </AlertDialogHeader>

        <AlertDialogFooter>
          <AlertDialogCancel variant="outline">Cancelar</AlertDialogCancel>
          <AlertDialogAction variant="destructive" disabled={deleting} onClick={handleDeleteRecipe}>
            Sim, remova
            {deleting ? <Spinner data-icon="inline-end" /> : null}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}
