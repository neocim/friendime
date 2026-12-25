run-db:
    docker run --rm --name friendime_db \
        -p 5432:5432 \
        -e POSTGRES_USER=admin \
        -e POSTGRES_PASSWORD=admin \
        -e POSTGRES_DB=db \
        postgres:17-alpine

# update this
migrate:
    sea-orm-cli migrate -u postgres://admin:admin@localhost/db up
