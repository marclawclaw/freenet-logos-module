---
name: verify-freenet-module
description: Prove that the packaged freenet_node_module runs a working Freenet node in a real Logos daemon - another module starts it, data goes to a second node and back, nothing stays behind after an unload or a crash. Use after changing the module, its package, run.sh or the Freenet version, or before saying that the node works.
---

# Verify the Freenet node module

`freenet_node_module` has no screen: other Logos modules call it. The script [`rig`](rig) installs the real package in a real Logos daemon, and calls it through a small module, as Hurdling Cats' Freenet adapter would. A second Freenet node stands for the rest of Freenet. A proof is **the log of the steps and the snapshots, read by you**.

Each run has its own network, which leads nowhere, and its own Logos directory. It can't touch the real Freenet, nor a Logos or Freenet of the person, and runs can go side by side. It needs Linux, Nix with flakes, `openssl`, `curl` and `unshare`.

## The short way

From the root of the repository:

```sh
rig=.claude/skills/verify-freenet-module/rig
$rig build                      # after each change; new files must be known to git (git add)
$rig start && $rig doctor
$rig follow store-and-fetch     # one feature of features/
$rig stop                       # prints where the evidence is
```

All features, one after the other in one run, take one to four minutes.

## Launch

- `rig build` builds the package `.#lgx`, the calling module `.#test-caller-lgx` and `logosctl`, and fetches Freenet's node and its tool `fdev`, whose sums are checked. The first time takes about ten minutes; after a change of the module, about one.
- `rig start` takes about 5 seconds. "Ready" means that the module answers the calling module, and that the other node answers. The module's node doesn't run yet: `rig ask start`. It refuses if the sources changed since the build.
- `rig stop` ends it.

## Doctor

`rig doctor` changes nothing. It checks that the build is of the sources as they are, that the network leads nowhere, that the daemon, the module and the other node answer, that both nodes are of the right version, and that the node's address is a port of this run. Run it first when anything looks off.

## Drive

Read [`features/README.md`](features/README.md), then the file of the feature. If a change isn't covered by one, drive it by hand and add it.

```sh
$rig ask start                              # what the calling module gets
$rig wait state=running peers=1             # fails after 60 seconds
$rig publish module note "Hello"            # into Freenet, through the module's node
$rig read other note "Hello"                # out of it, from the other node
$rig snap hello                             # status, processes and open ports
```

`rig` without arguments lists all commands. Each fails when it isn't so.

## Evidence

It is in `target/verify-freenet-module/evidence/<date>-<time>-<run>/`, which git ignores:

| File | What |
|---|---|
| `steps.log` | The commit, then each command with its time, output and result |
| `<name>.txt` | The snapshots: the status, the run's processes, its open ports |
| `node.log`, `other-node.log`, `daemon.log` | What the nodes and Logos wrote |

What counts as a proof:

- **Through Logos.** Ask through the calling module (`rig ask`), not by starting `freenet` or the Rust code yourself.
- **Data from the other side.** "Running" says little. Read from the other node what was put in through the module's.
- **The system, not only the status.** After a stop, `rig gone` looks for processes and the open port.
- **Stand-ins named.** The second node is a real Freenet node on the same computer. The package is the one for Nix builds of Logos (`.#lgx`), run by `logosctl`. Say so.

Say what was not covered, and give the person the files that show the claim.

## Cleanup

`rig stop` ends every process in the run's own network, and only those, then deletes the run's directory in `/tmp`. It fails if something had to be killed, because then the module left it behind. Run it after a failed try as well. The evidence is never deleted.

## What this doesn't cover

- **The real Freenet.** Nothing here shows that the node gets through somebody's router, how long data takes, or that today's network still accepts this version.
- A released Basecamp, which takes `.#lgx-portable`, and macOS and ARM.
- River rooms, as Hurdling Cats uses them. That belongs to `verify-hurdling-cats` in its repository.
- The network is made with the module's hook for tests, the file `test-arguments` in its data directory. Only the feature `no-network` starts the node exactly as a person's Logos does.

When the module has changed and a recipe no longer fits, bring the map back in line. After an update of Freenet, `rig build` says that the sum of `fdev` has to change too.
