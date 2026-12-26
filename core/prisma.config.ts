import 'dotenv/config'
import { definePrismaConfig } from 'prisma/config'
import { defineConfig } from '@prisma/orm-postgres/config'

export default definePrismaConfig({
  orm: defineConfig({
    contract: './db/prisma/contracts/**/*.prisma',
    output: './db/generated/prisma',
    migrations: { dir: './db/prisma/migrations' },
    db: {
      connection: process.env['DATABASE_URL'],
    },
  }),
})
