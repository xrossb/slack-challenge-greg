# Slack Challenge

Edward Allen (hi@eallen.me), 2022

This project contains the source for a tool called `greg`.

* Required configuration is implemented in `hosts.yml` and `tasks.yml`.
* `./files` contains the PHP application.
* `.devcontainer` was used to test `./bootstrap.sh`.

## Quick Start

[Rust](https://www.rust-lang.org) (and `cargo`) is required. Install with [rustup](https://rustup.rs) or your system's package manager.

> Running `source ./bootstrap.sh` will install Rust using rustup and update the environment.

1. Install `greg`.

    ```sh
    cargo install --path ./greg
    ```

2. Run `greg` using provided host file and task file.

    ```sh
    greg tasks.yml hosts.yml
    ```

See the [`greg` documentation](greg/README.md) for more info.

### Testing locally (with Docker)

`target.Dockerfile`, `docker-compose.yml` and `docker_hosts.yml` have been provided to test deployment against a fleet of containers.

```sh
# Bring up the deploy targets.
docker-compose up -d --build

# Run the task sequence against the containers.
greg tasks.yml docker_hosts.yml

# Verify that everything is working as intended.
curl -sv "http://localhost:8080"
curl -sv "http://localhost:8081"

# Tear down the containers.
docker-compose down
```

### Deploying to production

`hosts.yml` contains the production hosts.

```sh
# Run the task sequence against production.
greg tasks.yml hosts.yml

# Verify that everything is working as intended.
curl -sv "http://54.152.241.240"
curl -sv "http://54.159.19.132"
```

## Room for improvement

In the interest of submitting this on-time, some things had to be sacrificed.
These are the things I would have liked to have included:

* Automated tests.
    * Very possible, all tasks are unit-testable with the current implementation.
* CI w/ GitHub Actions.
* Custom structured error types, using `thiserror`.
* Parallel execution of tasks.
* **Async.**
