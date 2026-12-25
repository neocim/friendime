run-dev:
    CONFIG_PATH="configs/dev.toml" cargo run

@migrate:
    just -E=./.env run-migrate-with-env

@run-migrate-with-env username=env("POSTGRES_USER") password=env("POSTGRES_PASSWORD") host=env("POSTGRES_HOST") port=env("POSTGRES_PORT") db=env("POSTGRES_DB"):
    sea-orm-cli migrate -u "postgres://{{ username }}:{{ password }}@{{ host }}:{{ port }}/{{ db }}" up

run-db:
    docker run --rm --name friendime_db \
        -p 5432:5432 \
        -e POSTGRES_USER=admin \
        -e POSTGRES_PASSWORD=admin \
        -e POSTGRES_DB=api \
        postgres:17-alpine
