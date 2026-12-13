import type React from 'react'

type ActionsProps = {
  children: React.ReactNode
}

export function Actions(props: ActionsProps) {
  return <div className="z-10">{props.children}</div>
}
