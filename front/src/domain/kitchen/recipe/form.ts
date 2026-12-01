export type RecipeTabItem = {
  type: 'recipe-data' | 'ingredients' | 'directions'
  trigger: string
  content: React.ReactNode
}
