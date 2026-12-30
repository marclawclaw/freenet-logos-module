# Unloading and crashes

However the module, its process or Logos ends, no node stays behind. The next start has the same node with its data.

## Sub-features

- `unload` ends the node with the module, and loading gives it back.
- `node-crash` starts the node again when it ends by itself.
- `module-crash` ends the node when the module's process is killed.
- `daemon-crash` ends the node when Logos is killed.

## How to get to it (user POV)

- Close Logos, unload or update the module, or have something crash.

## Driving it with rig

Preconditions:

- A run where `doctor` finds nothing wrong, and no website is called `diary`.

- **Something to lose.** `rig ask start`, `rig wait state=running peers=1`, `rig publish module diary "Day one"`, `rig snap before`. From here on, the other node is away, so what comes back can only be the module's own: `rig other stop`.
- **Unload.** `rig logos unload`, `rig gone`, `rig snap unloaded`, `rig logos load`, `rig wait state=stopped`, `rig ask start`, `rig wait state=running`, `rig read module diary "Day one"`.
- **The node crashes.** `rig kill node`, `rig renewed`, `rig read module diary "Day one"`, `rig snap after-node-crash`. Nobody asked again.
- **The module crashes.** `rig kill module`, `rig gone`, `rig snap after-module-crash`.
- **Logos crashes.** `rig logos unload`, `rig logos load`, `rig ask start`, `rig wait state=running`, `rig kill daemon`, `rig gone`, `rig snap after-daemon-crash`.
- **Back again.** `rig logos start`, `rig logos load`, `rig ask start`, `rig wait state=running`, `rig read module diary "Day one"`.
- **Proof.** No snapshot named `unloaded` or `after-…-crash` has a process of the module's node, except `after-node-crash`, where it is a new one.

## Gotchas

- Who asked for the node is forgotten when the module ends. The modules that need it have to call `start()` again.
- After three crashes at once, the wait before the next try grows, up to a minute.
- Not driven: a computer that loses power, and a full disk.
