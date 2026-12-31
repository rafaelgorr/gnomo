import { cn, Toaster, useIsMobile } from '@gnomo/uikit'
import { Outlet, useRouter } from '@tanstack/react-router'
import { useEffect } from 'react'

import { BackButton } from '@/components/BackButton'

import { AppSidebar } from '../components/AppSidebar'
import { useConnector } from './connector'
import { MobileSidebarTrigger } from './MobileSidebarTrigger'

export function Root() {
  const router = useRouter()
  const { selectors } = useConnector()
  const { theme } = selectors

  const isMobile = useIsMobile()

  useEffect(() => {
    const root = window.document.documentElement

    root.classList.remove('light', 'dark')

    // if (theme === 'system') {
    //   const systemTheme = window.matchMedia('(prefers-color-scheme: dark)').matches
    //     ? 'dark'
    //     : 'light'

    //   root.classList.add(systemTheme)
    //   return
    // }

    root.classList.add(theme)
  }, [theme])

  return (
    <>
      <main className={cn('flex flex-col p-2 w-dvw h-dvh pt-4', !isMobile ? 'items-center' : '')}>
        <AppSidebar />
        <div className="flex justify-between px-2 items-center absolute top-2 left-0 right-0">
          <BackButton onClick={() => router.history.back()} />
          <MobileSidebarTrigger />
        </div>
        <div className={cn(!isMobile ? 'w-100 h-full' : 'h-full w-full')}>
          <Outlet />
        </div>
        <Toaster />
      </main>

      {/* {!import.meta.env.PROD ? <TanStackRouterDevtools /> : null} */}
    </>
  )
}
