#!/usr/bin/env -S node
import type { Contract as End } from '../../snapshots/fb3a5fb97d3e1d8c21763409b5001cdc301dfc020265a76d014cf32bca15468d/contract';
import endContract from '../../snapshots/fb3a5fb97d3e1d8c21763409b5001cdc301dfc020265a76d014cf32bca15468d/contract.json' with { type: 'json' };
import { Migration, MigrationCLI, col, fn, primaryKey, sql } from '@prisma/orm-postgres/migration';

export default class M extends Migration<never, End> {
  override readonly endContractJson = endContract;

  override get operations() {
    return [
      this.createSchema({ schema: 'kitchen' }),
      this.createSchema({ schema: 'public' }),
      this.createExtension({ schema: 'public', extension: 'unaccent' }),
      this.createTable({
        schema: 'kitchen',
        table: 'db_ingredient',
        columns: [
          col('description', 'character varying(100)', {
            notNull: true,
            codecRef: { codecId: 'sql/varchar@1', typeParams: { length: 100 } },
          }),
          col('id', 'uuid', {
            notNull: true,
            default: fn(sql`gen_random_uuid()`),
            codecRef: { codecId: 'pg/uuid@1' },
          }),
          col('recipe_id', 'uuid', { notNull: true, codecRef: { codecId: 'pg/uuid@1' } }),
        ],
        constraints: [primaryKey(['id'])],
      }),
      this.createTable({
        schema: 'kitchen',
        table: 'db_recipe',
        columns: [
          col('cook_time', 'int4', { notNull: true, codecRef: { codecId: 'pg/int4@1' } }),
          col('created_at', 'timestamp(6)', {
            notNull: true,
            default: fn(sql`now()`),
            codecRef: { codecId: 'pg/timestamp-date@1', typeParams: { precision: 6 } },
          }),
          col('deleted_at', 'timestamp(6)', {
            codecRef: { codecId: 'pg/timestamp-date@1', typeParams: { precision: 6 } },
          }),
          col('description', 'character varying(500)', {
            codecRef: { codecId: 'sql/varchar@1', typeParams: { length: 500 } },
          }),
          col('id', 'uuid', {
            notNull: true,
            default: fn(sql`gen_random_uuid()`),
            codecRef: { codecId: 'pg/uuid@1' },
          }),
          col('image_key', 'character varying(100)', {
            codecRef: { codecId: 'sql/varchar@1', typeParams: { length: 100 } },
          }),
          col('name', 'character varying(100)', {
            notNull: true,
            codecRef: { codecId: 'sql/varchar@1', typeParams: { length: 100 } },
          }),
          col('prep_time', 'int4', { notNull: true, codecRef: { codecId: 'pg/int4@1' } }),
          col('updated_at', 'timestamp(6)', {
            codecRef: { codecId: 'pg/timestamp-date@1', typeParams: { precision: 6 } },
          }),
        ],
        constraints: [primaryKey(['id'])],
      }),
      this.createTable({
        schema: 'kitchen',
        table: 'db_recipe_step',
        columns: [
          col('id', 'uuid', {
            notNull: true,
            default: fn(sql`gen_random_uuid()`),
            codecRef: { codecId: 'pg/uuid@1' },
          }),
          col('instruction', 'character varying(500)', {
            notNull: true,
            codecRef: { codecId: 'sql/varchar@1', typeParams: { length: 500 } },
          }),
          col('recipe_id', 'uuid', { notNull: true, codecRef: { codecId: 'pg/uuid@1' } }),
        ],
        constraints: [primaryKey(['id'])],
      }),
      this.createIndex({
        schema: 'kitchen',
        table: 'db_ingredient',
        index: 'db_ingredient_recipe_id_idx_bc78e692',
        columns: ['recipe_id'],
      }),
      this.createIndex({
        schema: 'kitchen',
        table: 'db_recipe_step',
        index: 'db_recipe_step_recipe_id_idx_bc78e692',
        columns: ['recipe_id'],
      }),
      this.addForeignKey({
        schema: 'kitchen',
        table: 'db_ingredient',
        foreignKey: {
          name: 'db_ingredient_recipe_id_fkey',
          columns: ['recipe_id'],
          references: { schema: 'kitchen', table: 'db_recipe', columns: ['id'] },
          onDelete: 'cascade',
        },
      }),
      this.addForeignKey({
        schema: 'kitchen',
        table: 'db_recipe_step',
        foreignKey: {
          name: 'db_recipe_step_recipe_id_fkey',
          columns: ['recipe_id'],
          references: { schema: 'kitchen', table: 'db_recipe', columns: ['id'] },
        },
      }),
    ];
  }
}

MigrationCLI.run(import.meta.url, M);
