import {
  Button,
  cn,
  Drawer,
  DrawerContent,
  DrawerFooter,
  DrawerTrigger,
  Spinner,
  useIsMobile,
} from '@gnomo/uikit'
import { useParams } from '@tanstack/react-router'
import { EditIcon, PlusIcon } from 'lucide-react'
import React from 'react'

import { useAppDispatch } from '@/store/hooks'

import { useConnector } from './connector'
import { RecipeForm } from './RecipeForm'

type RecipeDrawerFormProps = React.ComponentProps<typeof Drawer>

// const drawerTriggerHandle = DrawerPrimitive.createHandle<{ recipe: Recipe }>()

export function RecipeDrawerForm(props: RecipeDrawerFormProps) {
  const { children, ...drawerProps } = props

  const recipeId = useParams({
    strict: false,
    select: (params) => params.recipeId,
  })

  const isMobile = useIsMobile()
  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector(recipeId)

  const { formState, creating, updating, recipe } = selectors

  const loading = creating || updating

  return (
    <Drawer
      {...drawerProps}
      swipeDirection="down"
      open={formState.open}
      onOpenChange={(open) => {
        if (!open) {
          dispatch(actions.setFormState({ type: 'recipe-data', open }))
        } else {
          dispatch(actions.setFormState({ ...formState, open }))
        }
      }}
      showSwipeHandle={isMobile}
    >
      <DrawerTrigger
        render={
          children ? (
            <>{children}</>
          ) : (
            <Button variant="tertiary" className="size-10">
              {recipe ? <EditIcon className="size-5" /> : <PlusIcon className="size-5" />}
            </Button>
          )
        }
      />
      <DrawerContent className={cn('h-screen flex', !isMobile ? 'max-w-100 ml-auto mr-auto' : '')}>
        <div className="flex-1 overflow-hidden">
          <RecipeForm
            id="recipe-form"
            recipe={recipe}
            setOpen={(open) => dispatch(actions.setFormState({ ...formState, open: !!open }))}
            className="h-full"
          />
        </div>
        <DrawerFooter>
          <Button type="submit" variant="tertiary" form="recipe-form" disabled={loading}>
            Salvar
            {loading ? <Spinner data-icon="inline-end" /> : null}
          </Button>
          <Button
            type="button"
            variant="outline"
            onClick={() => dispatch(actions.setFormState({ ...formState, open: false }))}
          >
            Cancelar
          </Button>
        </DrawerFooter>
      </DrawerContent>
    </Drawer>
  )
}
