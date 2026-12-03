import { toast } from '@gnomo/uikit'
import type { PayloadAction } from '@reduxjs/toolkit'
import type { AxiosError } from 'axios'
import { match, P } from 'ts-pattern'

import GnomeMessedUp from '@/assets/gnome_icon_messed_up.svg?react'

const mapActionTypeToLabel = (actionType: string) =>
  match(actionType)
    .with(P.string.includes('update'), () => 'Atualização feita com sucesso!')
    .with(P.string.includes('create'), () => 'Criação feita com sucesso!')
    .with(P.string.includes('delete'), () => 'Deleção feita com sucesso!')
    .otherwise(() => '')

export const mapActionTypeToSuccessToast = (actionType: string) => {
  toast.add({
    type: 'success',
    title: (
      <div className="flex gap-2 items-center justify-center">
        <div className="flex-1">
          <p className="flex-1">{mapActionTypeToLabel(actionType)}</p>
        </div>
      </div>
    ),
    priority: 'high',
  })
}

export const mapActionToErrorToast = (
  action: PayloadAction<AxiosError<{ error: string } | string>>,
) => {
  const responseData = action.payload.response?.data
  const error = typeof responseData === 'object' ? responseData.error : responseData

  toast.add({
    type: 'error',
    title: (
      <div className="flex gap-2 items-center justify-center">
        <div className="flex-1">
          <p className="flex-1">Problemas no servidor</p>
          <p className="text-accenttext-sm text-muted-foreground">
            {error ?? 'Erro no servidor do gnomo'}
          </p>
        </div>

        <GnomeMessedUp className="size-10" />
      </div>
    ),
    priority: 'high',
  })
}
