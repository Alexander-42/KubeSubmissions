FROM rust:1.97 AS build
WORKDIR /usr/src/app
COPY . .
RUN cargo install --path .


FROM ubuntu:24.04
COPY --from=build /usr/src/app/target/release/todo-backend /usr/local/bin/todo-backend
CMD ["todo-backend"]