# Without a network

When the node can't find Freenet, the module says so, keeps trying, and stops when asked.

## Sub-features

- `say` has the problem in the status.
- `stop` ends the tries.
- `recover` runs once there is a network.

## How to get to it (user POV)

- Start the node on a computer that is offline, or where a firewall is in the way.

## Driving it with rig

Preconditions:

- A fresh run, or one where `rig ask stop` came last, and `doctor` finds nothing wrong.

- **Offline.** `rig network none`, `rig ask start`, `rig wait problem~gateway peers=none 150`, `rig snap offline`.
- **Stop trying.** `rig ask stop`, `rig wait state=stopped`.
- **The network comes while it tries.** `rig ask start`, `rig wait problem~gateway 150`, `rig network private`, `rig wait state=running peers=1 problem=none 150`, `rig snap online`, `rig ask stop`, `rig gone`.
- **Proof.** `offline.txt` has the problem in words, and `online.txt` has none.

## Gotchas

- The node looks for the real Freenet here, and the run's network leads nowhere. So this also shows that a run can't reach it.
- How soon it gives up depends on how the computer looks up names: at once, or after a minute in which the state is `running` with no peers. So this feature takes from half a minute to four minutes.
- Each try waits longer than the one before, up to a minute.
- Not driven: losing the network while the node runs.
