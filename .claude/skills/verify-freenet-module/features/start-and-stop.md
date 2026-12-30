# Start and stop

A module asks for a Freenet node and gets one that answers at an address. When it no longer needs it, the node ends.

## Sub-features

- `idle` runs no node before somebody asks.
- `refuse` lets only modules start it.
- `start` has a node of the right version running, which found another one.
- `event` tells the module that its status changed.
- `local` keeps the node's address to this computer.
- `stop` ends the node, and closes its port.

## How to get to it (user POV)

- A module that depends on `freenet_node_module` calls `start()`, `status()` and `stop()`, and listens for `status_changed`.

## Driving it with rig

Preconditions:

- A fresh run: `rig` has `build` and `start` behind it, and `doctor` finds nothing wrong.

- **Before anybody asks.** `rig wait state=stopped address=none users=none`, `rig snap idle`. The snapshot has the module, and one Freenet node: the other one.
- **Something that is no module asks.** `rig refused`. The answer has the code `not_allowed`.
- **Ask for it.** `rig ask start`, `rig wait state=running peers=1 problem=none users=freenet_node_test_caller`. The first time, this includes unpacking the program.
- **The event.** `rig heard`.
- **It is what it says.** `rig version`, `rig local`, `rig snap running`. The snapshot has the node under the module's process.
- **Stop.** `rig ask stop`, `rig wait state=stopped address=none users=none`, `rig gone`, `rig snap stopped`.
- **Again.** `rig ask start`, `rig wait state=running peers=1`, `rig ask stop`, `rig gone`.
- **Proof.** In `idle.txt`, `running.txt` and `stopped.txt`, compare the processes and open ports.

## Gotchas

- `running` is true before there is a peer. Without a peer the node reaches nobody, so wait for `peers=1` too.
- The other node keeps port 46000 open. The module's node has another port at each start.
- Not driven: two modules that need the node at once. `cargo test` in `rust-lib/core` covers that, with a script in Freenet's place.
