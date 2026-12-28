import "@typespec/http";
import "./get.tsp";
import "./post.tsp";
import "./put.tsp";

using Http;

namespace Kitchen;

model ImageFile extends File {
  contentType: "image/jpeg" | "image/png" | "image/webp";
}

@route("/api/kitchen/recipes")
interface Recipes {
  @get
  list(): GetRecipesResponse;

  @get
  @route("/tags")
  list_tags(): GetRecipeTagsResponse;

  @get
  @route("/search")
  search(@query matcher?: string, @query tag_ids?: string[]): SearchRecipesResponse;

  @get
  @route("/{id}")
  get(@path id: string): GetRecipeResponse;

  @post
  create(@body request: CreateRecipeRequest): CreateRecipeResponse;

  @put
  @route("/{id}/image/generate")
  generate_recipe_image(@path id: string): GenerateRecipeImageResponse;

  @put
  @route("/{id}/image")
  upload_image(
    @header contentType: "multipart/form-data",
    @path id: string,
    @multipartBody body: {
      file: HttpPart<ImageFile>;
    },
  ): UpdateRecipeImageResponse;

  @delete
  @route("/{id}/image")
  delete_image(@path id: string): void;

  @put
  @route("/{id}")
  update(@path id: string, @body request: UpdateRecipeRequest): UpdateRecipeResponse;

  @delete
  @route("/{id}")
  delete(@path id: string): void;
}
