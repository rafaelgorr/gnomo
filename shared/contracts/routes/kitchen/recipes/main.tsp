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

  @post
  @route("/{id}/upload_image")
  upload_file(
    @header contentType: "multipart/form-data",
    @path id: string,
    @multipartBody body: {
      file: HttpPart<ImageFile>;
    },
  ): UploadRecipeResponse;

  @put
  @route("/{id}")
  update(@path id: string, @body request: UpdateRecipeRequest): UpdateRecipeResponse;

  @delete
  @route("/{id}")
  delete(@path id: string): void;
}
