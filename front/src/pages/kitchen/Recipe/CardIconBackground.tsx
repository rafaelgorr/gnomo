import type { LucideIcon } from 'lucide-react'

type CardIconBackgroundProps = {
  Icon: LucideIcon
}

export function CardIconBackground(props: CardIconBackgroundProps) {
  const { Icon } = props
  return (
    <Icon className="w-full h-full opacity-30 top-0 bottom-0 left-0 right-0 absolute text-background" />
  )
}
