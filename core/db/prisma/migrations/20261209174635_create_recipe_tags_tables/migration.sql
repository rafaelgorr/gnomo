-- CreateTable
CREATE TABLE "kitchen"."db_recipe_tag" (
    "id" UUID NOT NULL DEFAULT gen_random_uuid(),
    "code" VARCHAR(50) NOT NULL,
    "label" VARCHAR(25) NOT NULL,
    "created_at" TIMESTAMP(6) NOT NULL DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT "db_recipe_tag_pkey" PRIMARY KEY ("id")
);

-- CreateTable
CREATE TABLE "kitchen"."db_tags_on_recipes" (
    "recipe_id" UUID NOT NULL,
    "tag_id" UUID NOT NULL,
    "assigned_at" TIMESTAMP(6) NOT NULL DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT "db_tags_on_recipes_pkey" PRIMARY KEY ("recipe_id","tag_id")
);

-- CreateIndex
CREATE UNIQUE INDEX "db_recipe_tag_code_key" ON "kitchen"."db_recipe_tag"("code");

-- CreateIndex
CREATE INDEX "db_recipe_tag_code_idx" ON "kitchen"."db_recipe_tag"("code");

-- AddForeignKey
ALTER TABLE "kitchen"."db_tags_on_recipes" ADD CONSTRAINT "db_tags_on_recipes_recipe_id_fkey" FOREIGN KEY ("recipe_id") REFERENCES "kitchen"."db_recipe"("id") ON DELETE RESTRICT ON UPDATE CASCADE;

-- AddForeignKey
ALTER TABLE "kitchen"."db_tags_on_recipes" ADD CONSTRAINT "db_tags_on_recipes_tag_id_fkey" FOREIGN KEY ("tag_id") REFERENCES "kitchen"."db_recipe_tag"("id") ON DELETE RESTRICT ON UPDATE CASCADE;
