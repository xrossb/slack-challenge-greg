# greg

`greg` automates configuration management.

* See [available tasks](#available-tasks).

## Installation

[Rust](https://www.rust-lang.org) (and `cargo`) required.

```sh
# Pretend you've just git cloned greg.
cargo install --path ./greg
```

## Usage

Run a task sequence against a collection of hosts:

```sh
# greg <tasks file> <hosts file>
greg tasks.yml hosts.yml
```

## Writing hosts files

Hosts files are YAML files containing an list of target definitions. A single target has the schema:

```yaml
  # Optional.
  # Custom name for the target.
  # Defaults to the `host` property.
- name: String

  # Required.
  # Hostname or IP address of the target.
  host: String

  # Optional.
  # Defaults to 22.
  port: Integer

  # Optional.
  # Defaults to local username.
  username: String

  # Optional.
  # None = Passwordless authentication.
  password: String
```

### Example

```yaml
- name: ETCD
  host: etcd01.k8s.eallen.me
- host: control01.k8s.eallen.me
  port: 2222
- host: worker01.k8s.eallen.me
  username: ubuntu
  password: secret
```

## Writing tasks files

Tasks files are also YAML files, but contain a top-level object with two keys:

* `tasks:` contains a list of task definitions which are always run when this tasks file is run.
* `triggers:` also contains a list of task definitions, but are only run when another task includes it's name in its `trigger:` property and that task causes something to change on the systemm.

Task definitions use the following schema:

```yaml
  # Required.
  # Display name of the task.
- name: String

  # Optional.
  # Task(s) in `events:` to trigger when this task
  # changes the system.
  trigger: String | List<String>

  # Required.
  # Kind of task to run.
  # See available tasks below.
  kind: String

  # Required, if the task-kind has any required arguments.
  # See available tasks below for task-specific arguments.
  args: Object
```

### Example

```yaml
tasks:
- name: Install keepalived
  kind: apt
  args:
    package: keepalived
- name: Configure MongoDB
  trigger: Restart MongoDB
  kind: copy
  args:
    dest: /etc/mongod.conf
    src: files/mongod.conf
    mode: 644

events:
- name: Restart MongoDB
  kind: systemd
  args:
    unit: mongod
    state: restarted
```

## Available tasks

### `apt`

Manage apt packages.

```yaml
- kind: apt
  args:
    # Required.
    # Name(s) of the packages to manage.
    package: String | List<String>

    # Optional.
    # Defaults to "present".
    state: present | absent
```

### `copy`

Copy a file from your local machine.

```yaml
- kind: copy
  args:
    # Required.
    # Destination path on the target system.
    dest: String

    # Required.
    # Source file on your local machine.
    # Relative paths are relative to the tasks file.
    src: String

    # Optional.
    # Sets the file owner.
    # Defaults to the connecting user.
    owner: String

    # Optional.
    # Sets the file group.
    # Defaults to the connecting user's default group.
    group: String

    # Optional.
    # Sets the file permissions.
    # Defaults to the configured file mask on the target.
    mode: Integer
```

### `file`

Create, delete or customise the permissions of a file.

```yaml
- kind: file
  args:
    # Required.
    # File path on the target system.
    path: String

    # Optional.
    # Defaults to "present".
    state: present | absent

    # Optional.
    # Sets the file owner.
    # Nothing = Don't configure the owner.
    owner: String

    # Optional.
    # Sets the file group.
    # Nothing = Don't configure the group.
    group: String

    # Optional.
    # Sets the file permissions.
    # Nothing = Don't configure permissions.
    mode: Integer
```

### `systemd`

Manage a systemd unit.

```yaml
- kind: systemd
  args:
    # Required.
    # Name of the systemd unit to manage.
    unit: String

    # Required.
    state: started | stopped | restarted
```
