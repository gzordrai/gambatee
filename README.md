# Gambatee

A Discord bot that tracks the time spent in voice channels, posts weekly and monthly rankings,
and creates a personal wrap at the end of the year.

## Features

- **Voice stats:** records voice sessions and posts the weekly and monthly rankings
- **Channels on demand:** joining the generator channel creates a new voice channel, with a random name that can be common, rare, epic or legendary
- **Wrap:** a card with your title, badge, record and rank for the year
- **Dashboards:** Grafana, connected to the same database

## Commands

| Command | Description |
|---|---|
| `/wrap` | Shows your wrap of the year (only when built with the `wrap` feature) |
| `/drops` | Lists the channel names you can get |
| `/info` | Shows the bot version and the data it records |
| `/delete` | Deletes all your data |

## Run with Docker

1. Copy `.env.example` to `.env` and fill it in.
2. Edit `config.toml`:

   | Section | Content |
   |---|---|
   | `generator` | Generator channel, its category and the AFK channel |
   | `stats` | Channel and schedules of the rankings |
   | `drop_rates` | Chance of each rarity, in % |
   | `channels` | Channel names for each rarity |
   | `wrap` | Year, titles and badges |

3. Start everything:

   ```sh
   docker compose up -d --build
   ```

Database migrations run when the bot starts.

## Development

You need Rust, Docker and [sqlx-cli](https://crates.io/crates/sqlx-cli).

```sh
docker compose up -d postgres
sqlx migrate run
cargo check --features wrap
```

After changing a query or a migration, update the offline query cache and commit it:

```sh
cargo sqlx prepare -- --all-features
```

## Wrap

The wrap is behind a Cargo feature, so it can be deployed only at the end of the year. To include it, set the build argument in the compose file:

```yaml
build:
  context: .
  args:
    FEATURES: wrap
```

## Data

The bot stores Discord user IDs, usernames, and the duration and date of voice sessions. It never records messages or audio.

## Credits

The wrap uses the [Alegreya Sans](https://fonts.google.com/specimen/Alegreya+Sans) and [Grenze Gotisch](https://fonts.google.com/specimen/Grenze+Gotisch) fonts, under the SIL Open Font License.
