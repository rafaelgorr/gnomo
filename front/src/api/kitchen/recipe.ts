import {
  mapCreateRecipeToApi,
  mapListRecipeToDomain,
  mapRecipeTagToDomain,
  type MapRecipeToApiParams,
  mapRecipeToDomain,
  type Recipe,
  type RecipeTag,
} from '@/domain'
import type { paths } from '@/generated/contracts/kitchen'

import { api } from '..'

export type GetRecipesResponse =
  paths['/api/kitchen/recipes']['get']['responses']['200']['content']['application/json']

export type GetRecipes = {
  input: void
  output: Recipe[]
}

export const getRecipes = async (): Promise<GetRecipes['output']> => {
  const { data } = await api.get<GetRecipesResponse>('/api/kitchen/recipes')

  return data.recipes.map(mapListRecipeToDomain)
}

export type SearchRecipesQueryParams =
  paths['/api/kitchen/recipes/search']['get']['parameters']['query']

export type SearchRecipesResponse =
  paths['/api/kitchen/recipes/search']['get']['responses']['200']['content']['application/json']

export type SearchRecipes = {
  input: { matcher?: string; tagIds?: string[] }
  output: Recipe[]
}

export const searchRecipes = async (
  input: SearchRecipes['input'],
): Promise<SearchRecipes['output']> => {
  const { data } = await api.get<SearchRecipesResponse>('/api/kitchen/recipes/search', {
    params: {
      matcher: input.matcher,
      tag_ids: input.tagIds,
    } as SearchRecipesQueryParams,
    paramsSerializer: { indexes: null },
  })

  return data.recipes.map(mapListRecipeToDomain)
}

export type GetRecipe = {
  input: { id: string }
  output: Recipe
}

export type GetRecipeResponse =
  paths['/api/kitchen/recipes/{id}']['get']['responses']['200']['content']['application/json']

export const getRecipe = async (input: GetRecipe['input']): Promise<GetRecipe['output']> => {
  const { data } = await api.get<GetRecipeResponse>(`/api/kitchen/recipes/${input.id}`)

  return mapRecipeToDomain(data.recipe)
}

export type PostRecipeRequest =
  paths['/api/kitchen/recipes']['post']['requestBody']['content']['application/json']

export type PostRecipeResponse =
  paths['/api/kitchen/recipes']['post']['responses']['200']['content']['application/json']

export type CreateRecipe = {
  input: MapRecipeToApiParams
  output: Recipe
}

export const createRecipe = async (
  input: CreateRecipe['input'],
): Promise<CreateRecipe['output']> => {
  const { data } = await api.post<PostRecipeResponse>(
    `/api/kitchen/recipes`,
    mapCreateRecipeToApi(input),
  )

  return mapRecipeToDomain(data.recipe)
}

export type PutRecipeRequest =
  paths['/api/kitchen/recipes/{id}']['put']['requestBody']['content']['application/json']

export type PutRecipeResponse =
  paths['/api/kitchen/recipes/{id}']['put']['responses']['200']['content']['application/json']

export type UpdateRecipe = {
  input: { id: string } & MapRecipeToApiParams
  output: Recipe
}

export const updateRecipe = async (
  input: UpdateRecipe['input'],
): Promise<UpdateRecipe['output']> => {
  const { id, ...body } = input
  const { data } = await api.put<PutRecipeResponse>(
    `/api/kitchen/recipes/${id}`,
    mapCreateRecipeToApi(body),
  )

  return mapRecipeToDomain(data.recipe)
}

export type DeleteRecipe = {
  input: { id: string }
  output: void
}

export const deleteRecipe = async (
  input: DeleteRecipe['input'],
): Promise<DeleteRecipe['output']> => {
  await api.delete<PutRecipeResponse>(`/api/kitchen/recipes/${input.id}`)
}

export type GetRecipeTagsResponse =
  paths['/api/kitchen/recipes/tags']['get']['responses']['200']['content']['application/json']

export type GetRecipeTags = {
  input: void
  output: RecipeTag[]
}

export const getRecipeTags = async (): Promise<GetRecipeTags['output']> => {
  const { data } = await api.get<GetRecipeTagsResponse>('/api/kitchen/recipes/tags')

  return data.tags.map(mapRecipeTagToDomain)
}

export type UploadRecipeImageResponse =
  paths['/api/kitchen/recipes/{id}/image']['put']['responses']['200']['content']['application/json']

export type UpdateRecipeImage = {
  input: { id: string; file: File }
  output: { url: string }
}

export const updateRecipeImage = async (
  input: UpdateRecipeImage['input'],
): Promise<UpdateRecipeImage['output']> => {
  const formData = new FormData()
  formData.append('file', input.file)

  const { data } = await api.put<UploadRecipeImageResponse>(
    `/api/kitchen/recipes/${input.id}/image`,
    formData,
  )

  return { url: data.url }
}

export type GenerateRecipeImageResponse =
  paths['/api/kitchen/recipes/{id}/image/generate']['put']['responses']['200']['content']['application/json']

export type GenerateRecipeImage = {
  input: { id: string }
  output: { url: string }
}

export const generateRecipeImage = async (
  input: GenerateRecipeImage['input'],
): Promise<GenerateRecipeImage['output']> => {
  const { data } = await api.put<UploadRecipeImageResponse>(
    `/api/kitchen/recipes/${input.id}/image/generate`,
  )

  return { url: data.url }
}

export type DeleteRecipeImageResponse =
  paths['/api/kitchen/recipes/{id}/image']['delete']['responses']['204']['content']

export type DeleteRecipeImage = {
  input: { id: string }
  output: void
}

export const deleteRecipeImage = async (
  input: DeleteRecipeImage['input'],
): Promise<DeleteRecipeImage['output']> => {
  await api.delete<UploadRecipeImageResponse>(`/api/kitchen/recipes/${input.id}/image`)
}
