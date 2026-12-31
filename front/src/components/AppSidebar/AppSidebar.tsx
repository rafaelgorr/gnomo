import { Button, Sidebar, SidebarContent, SidebarTrigger, useSidebar } from '@gnomo/uikit'
import { Link } from '@tanstack/react-router'
import { MoonIcon, SunIcon } from 'lucide-react'
import { motion } from 'motion/react'

import gnome from '@/assets/gnome.png'
import { useAppDispatch } from '@/store/hooks'

import { AppSidebarContent } from './AppSidebarContent'
import { useConnector } from './connector'

export function AppSidebar() {
  const dispatch = useAppDispatch()
  const { actions, selectors } = useConnector()

  const { state, toggleSidebar, isMobile } = useSidebar()
  const isCollapsed = state === 'collapsed'

  const gnomeImg = (
    <motion.img
      layoutId="gnome-image"
      src={gnome}
      className="w-10 h-auto rounded-lg"
      transition={{ layout: { duration: 0.1 } }}
    />
  )

  return (
    <Sidebar
      variant="inset"
      side={isMobile ? 'right' : 'left'}
      collapsible="icon"
      className="p-2 bg-accent text-nowrap"
    >
      {isCollapsed ? (
        <div className="flex flex-col gap-4 items-center">
          <SidebarTrigger />
          {gnomeImg}
        </div>
      ) : (
        <div className="flex items-center justify-center">
          <div className="w-full flex items-center justify-between">
            <Link
              to="/"
              className="flex justify-center items-center gap-2"
              onClick={isMobile ? toggleSidebar : undefined}
            >
              {gnomeImg}
              <p className="font-bold">Casa do gnomo</p>
            </Link>
            <Button size="icon-lg" variant="ghost" onClick={() => dispatch(actions.toggleTheme())}>
              {selectors.theme === 'light' ? <MoonIcon /> : <SunIcon />}
            </Button>
          </div>
          <SidebarTrigger />
        </div>
      )}

      <SidebarContent className={isCollapsed ? 'hidden' : ''}>
        <AppSidebarContent />
      </SidebarContent>
    </Sidebar>
  )
}
