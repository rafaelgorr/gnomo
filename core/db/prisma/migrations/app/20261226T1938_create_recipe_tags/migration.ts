#!/usr/bin/env -S node
import type { Contract as End } from '../../snapshots/3f2e7e8976f07a6af0e002f4a9aab419d7e271d7728f0a027dbbc6c3dbc8564c/contract';
import endContract from '../../snapshots/3f2e7e8976f07a6af0e002f4a9aab419d7e271d7728f0a027dbbc6c3dbc8564c/contract.json' with { type: 'json' };
import type { Contract as Start } from '../../snapshots/fb3a5fb97d3e1d8c21763409b5001cdc301dfc020265a76d014cf32bca15468d/contract';
import startContract from '../../snapshots/fb3a5fb97d3e1d8c21763409b5001cdc301dfc020265a76d014cf32bca15468d/contract.json' with { type: 'json' };
import { Migration, MigrationCLI, col, fn, primaryKey, sql } from '@prisma/orm-postgres/migration';

export default class M extends Migration<Start, End> {
  override readonly startContractJson = startContract;
  override readonly endContractJson = endContract;

  override get operations() {
    return [
      this.createTable({
        schema: 'kitchen',
        table: 'db_recipe_tag',
        columns: [
          col('code', 'character varying(50)', {
            notNull: true,
            codecRef: { codecId: 'sql/varchar@1', typeParams: { length: 50 } },
          }),
          col('created_at', 'timestamp(6)', {
            notNull: true,
            default: fn(sql`now()`),
            codecRef: { codecId: 'pg/timestamp-date@1', typeParams: { precision: 6 } },
          }),
          col('id', 'uuid', {
            notNull: true,
            default: fn(sql`gen_random_uuid()`),
            codecRef: { codecId: 'pg/uuid@1' },
          }),
          col('label', 'character varying(25)', {
            notNull: true,
            codecRef: { codecId: 'sql/varchar@1', typeParams: { length: 25 } },
          }),
        ],
        constraints: [primaryKey(['id'])],
      }),
      this.createTable({
        schema: 'kitchen',
        table: 'db_tags_on_recipes',
        columns: [
          col('assigned_at', 'timestamp(6)', {
            notNull: true,
            default: fn(sql`now()`),
            codecRef: { codecId: 'pg/timestamp-date@1', typeParams: { precision: 6 } },
          }),
          col('recipe_id', 'uuid', { notNull: true, codecRef: { codecId: 'pg/uuid@1' } }),
          col('tag_id', 'uuid', { notNull: true, codecRef: { codecId: 'pg/uuid@1' } }),
        ],
        constraints: [primaryKey(['recipe_id', 'tag_id'])],
      }),
      this.addUnique({
        schema: 'kitchen',
        table: 'db_recipe_tag',
        constraint: 'db_recipe_tag_code_key',
        columns: ['code'],
      }),
      this.createIndex({
        schema: 'kitchen',
        table: 'db_tags_on_recipes',
        index: 'db_tags_on_recipes_recipe_id_idx_bc78e692',
        columns: ['recipe_id'],
      }),
      this.createIndex({
        schema: 'kitchen',
        table: 'db_tags_on_recipes',
        index: 'db_tags_on_recipes_tag_id_idx_94b47830',
        columns: ['tag_id'],
      }),
      this.addForeignKey({
        schema: 'kitchen',
        table: 'db_tags_on_recipes',
        foreignKey: {
          name: 'db_tags_on_recipes_recipe_id_fkey',
          columns: ['recipe_id'],
          references: { schema: 'kitchen', table: 'db_recipe', columns: ['id'] },
        },
      }),
      this.addForeignKey({
        schema: 'kitchen',
        table: 'db_tags_on_recipes',
        foreignKey: {
          name: 'db_tags_on_recipes_tag_id_fkey',
          columns: ['tag_id'],
          references: { schema: 'kitchen', table: 'db_recipe_tag', columns: ['id'] },
        },
      }),
    ];
  }
}

MigrationCLI.run(import.meta.url, M);
