import { createRootRoute } from '@tanstack/react-router'

import { NotFoundRoute } from '@/components/NotFoundRoute'
import { Root } from '@/pages/Root'

export const Route = createRootRoute({
  component: Root,
  notFoundComponent: () => <NotFoundRoute />,
})
