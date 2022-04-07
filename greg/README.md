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
* `triggers:` also contains a list of task definitions, but are only run when another task includes it's name in its `trigger:` property and that task causes something to change on the system.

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

  # Required.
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

## Basic architecture of `greg`

### Abstractions

`greg` is underpinned by two abstractions; `Host` and `Task`.
A `Task` applies some state or change to a `Host`.

![](image/host_and_task.png)

* `Host` exposes two methods:
    * `exec(command)`: Run a command on the remote host.
    * `upload(dest_path, file_content)`: Upload a file to the remote host.

    Using these, all required operations can be implemented.

* `Task` exposes `apply(host)`: Apply this task to a host.

Right now, there is only a single implementation of `Host`, which uses the ssh2 library to issue commands and upload files.

![](image/hosts.png)

For every "kind" of task, there is a concrete implementation, i.e. `CopyTask` implements `Task`, which acts as the

![](image/tasks.png)

### Executing tasks

The main flow of control between tasks is managed by a `TaskSequence`.

![](image/task_sequence.png)

In `greg`, a `TaskSequence` is created from config, containing an ordered collection (`Vec`) of tasks which always run, and a map (`HashMap`) of names to tasks for triggerable events.

`apply_all` will apply all tasks to all hosts, with the following behaviour:

```text
run_task(task, host) =
  changed = task.apply(host)
  if changed:
    foreach trigger in task.triggers:
      run_task(events[trigger], host)

foreach host in hosts:
  foreach task in tasks:
    run_task(host, task)
```

### Parsing configs

The majority of parsing and validation is handled by a library called `serde`, which automates implementation of (de)serialisation.

This way, parsing returns pre-validated `TaskFile` and `HostFile` structs, which are guaranteed to contain the correct fields/types.

Since the `args:` field on tasks has different requirements depending on the `kind:` field (and the concrete `Task` also changes), the `TaskRegistry` is required.

![](image/task_registry.png)

1. At program startup, all of the available tasks are "registered" into the registry.

    What is actually "registered" is the `kind:` string and its corresponding `TaskFactory` (a function).

2. When a task needs to be created based on spec (from config), it matches the `kind:` to the appropriate factory and returns a new `Task`.

    * `TaskSpec` contains the name, kind and args of a task.

### All together

1. All available task kinds are registered into the `TaskRegistry`.
2. Config is parsed into `TaskFile` and `HostFile` structs.
3. Using the `TaskRegistry` to create concrete tasks from the spec, a `TaskSequence` is assembled.
4. A connection is established with each host, creating a usable `Host` from each `HostSpec` in the `HostFile`.
5. Control is given to the `TaskSequence` to execute each `Task` against each `Host`.
