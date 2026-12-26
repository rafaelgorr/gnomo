#!/usr/bin/env -S node
import type {
  Contract as End,
  Contract as Start,
} from '../../snapshots/3f2e7e8976f07a6af0e002f4a9aab419d7e271d7728f0a027dbbc6c3dbc8564c/contract'
import endContract from '../../snapshots/3f2e7e8976f07a6af0e002f4a9aab419d7e271d7728f0a027dbbc6c3dbc8564c/contract.json' with { type: 'json' }
import startContract from '../../snapshots/3f2e7e8976f07a6af0e002f4a9aab419d7e271d7728f0a027dbbc6c3dbc8564c/contract.json' with { type: 'json' }
import { Migration, MigrationCLI, rawSql } from '@prisma/orm-postgres/migration'

export default class M extends Migration<Start, End> {
  override readonly startContractJson = startContract
  override readonly endContractJson = endContract

  override get operations() {
    return [
      rawSql({
        id: 'seed_recipe_tags',
        invariantId: 'seed-recipe-tags',
        label: 'Seed recipe tags',
        operationClass: 'data',
        postcheck: [],
        target: {
          id: 'postgres',
          details: {
            schema: 'kitchen',
            objectType: 'table',
            name: 'db_recipe_tag',
          },
        },
        precheck: [],
        execute: [
          {
            description: 'Insert recipe tags',
            sql: `
              INSERT INTO "kitchen"."db_recipe_tag" (code, label)
                VALUES 
                  ('dinner', 'Dinner'),
                  ('lunch', 'Lunch'),
                  ('breakfast', 'Breakfast'),
                  ('dessert', 'Dessert'),
                  ('snack', 'Snack'),
                  ('healthy', 'Healthy'),
                  ('quick_and_easy', 'Quick & Easy'), 
                  ('vegetarian', 'Vegetarian'),
                  ('high_protein', 'High-Protein'),
                  ('comfort_food', 'Comfort Food')
                ON CONFLICT (code) DO NOTHING;
              `,
          },
        ],
      }),
    ]
  }
}

MigrationCLI.run(import.meta.url, M)
