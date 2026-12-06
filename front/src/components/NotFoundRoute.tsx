import gnomeNotFound from '@/assets/gnome_not_found.png'

export function NotFoundRoute() {
  return (
    <div className="h-full w-full flex flex-col gap-8 items-center justify-center">
      <img src={gnomeNotFound} />
      <p className="font-bold text-2xl">Página não encontrada...</p>
    </div>
  )
}
