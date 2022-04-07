# Slack Challenge

Edward Allen (hi@eallen.me), 2022

This project contains the source for a tool called `greg`.

* Example configuration is implemented in `hosts.yml` and `tasks.yml`.
* `./files` contains the PHP application.

## Quick Start

[Rust](https://www.rust-lang.org) (and `cargo`) is required. Install with [`rustup`](https://rustup.rs) or your system's package manager.

1. Install `greg`.

    ```sh
    cargo install --path ./greg
    ```

2. Run `greg` using provided host file and task file.

    ```sh
    greg tasks.yml hosts.yml
    ```

See the [`greg` documentation](greg/README.md) for more usage info.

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
