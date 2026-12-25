run-db:
    docker run --rm --name friendime_db \
        -p 5432:5432 \
        -e POSTGRES_USER=admin \
        -e POSTGRES_PASSWORD=admin \
        -e POSTGRES_DB=db \
        postgres:17-alpine

# update this ______________+0sada-s=f0asflak;sjfas
migrate:
    sea-orm-cli migrate -u postgres://admin:admin@localhost/db up
