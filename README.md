# Freenet node for Logos

`freenet_node_module` is a Logos core module that runs a [Freenet](https://freenet.org) node for the modules that need one,
so that nobody has to install Freenet. It comes with the program `freenet` 1.0.2, as the Freenet project released it.

**It has not been on the real Freenet yet.** Its tests use real nodes that find each other on one computer.

## Using it from a module

Name `freenet_node_module` in your module's `dependencies`, then:

1. Call `start()`. It answers at once.
2. Call `status()` until its `state` is `running`, and again whenever `status_changed` comes. `address`, such as
   `127.0.0.1:41234`, is where the node's WebSocket is: `ws://<address>/v1/contract/command`. It is another one after each
   start, and also when the node had to be started again.
3. Call `stop()` when you no longer need the node. It ends when no module needs it.

[module.lidl](module.lidl) has the whole contract. `peers` says how many other nodes it is connected to. While that is 0,
the node answers but reaches nobody.

## What to know

- **The node is a program of its own,** which the module starts, looks after and ends. Freenet's code ends its process on
  some errors, and checks contracts by starting itself again, neither of which works inside a Logos host. It ends with the
  module, also when the module's process is killed. When it ends by itself, it is started again, after up to a minute.
- **It is not the person's own Freenet.** It has its own data and settings, in the module's directory, and leaves port 7509
  alone. Telemetry is off.
- **It takes part in the network** while it runs: it keeps and passes on other people's data, by Freenet's own defaults with
  up to 5 GiB of disk. The nodes it connects to see this computer's IP address.
- **Any program on this computer can use it,** as with every Freenet node: its address asks for no password.
- **It doesn't update itself.** Freenet releases often, and old nodes are at some point turned away. So a new release of
  Freenet needs one of this module: [freenet.nix](freenet.nix) says how.
- Linux and macOS, on x86-64 and ARM. Only Linux on x86-64 has been tried.

## Building and testing

- `nix build .#lgx` for a Basecamp built with Nix, `nix build .#lgx-portable` for a released one.
- `cargo test` in `rust-lib/core`: with scripts in Freenet's place.
- `tests/live.sh`: real nodes.
- `.claude/skills/verify-freenet-module/rig`: the package in a Logos daemon, with data going to another node and back, and
  crashes. [SKILL.md](.claude/skills/verify-freenet-module/SKILL.md) says how, for people and agents.

The last two give themselves a network without a way out, so they never touch the real Freenet. They need Linux.

## Licence

The code here is under MIT or Apache-2.0. The packages also contain Freenet's own release archive, unchanged, which is under the
[AGPL-3.0](LICENSE-FREENET.md); its source is at
[freenet-core v1.0.2](https://github.com/freenet/freenet-core/tree/v1.0.2). This is not made, supported or endorsed by the
Freenet project.
