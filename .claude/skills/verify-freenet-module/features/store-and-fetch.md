# Store and fetch data

What a module puts into its node arrives at another Freenet node, and the other way round. It is still there after the node was stopped.

## Sub-features

- `out` puts data in through the module's node, and gets it from the other one.
- `in` puts data in through the other node, and gets it from the module's.
- `change` brings a new version across.
- `keep` has the data after a restart, with no other node to get it from.

## How to get to it (user POV)

- A module, or a browser, uses the `address` of the status: the WebSocket `/v1/contract/command`, or a page under `/v1/contract/web/`.

## Driving it with rig

Preconditions:

- A run where `doctor` finds nothing wrong, and no website is called `leaflet` or `poster`.
- The data are small websites. Freenet's own tool `fdev` puts them in over the WebSocket, and each has its own contract, which the nodes run.

- **Start.** `rig ask start`, `rig wait state=running peers=1`.
- **Out.** `rig publish module leaflet "Seed swap on Sunday"`, `rig read other leaflet "Seed swap on Sunday"`.
- **In.** `rig publish other poster "Bring a jar"`, `rig read module poster "Bring a jar"`.
- **Change, both ways.** `rig publish other leaflet "Seed swap on Monday"`, `rig read module leaflet "Seed swap on Monday"`, `rig publish module poster "Bring two jars"`, `rig read other poster "Bring two jars"`, `rig snap exchanged`.
- **Keep.** End both nodes, and start only the module's: `rig ask stop`, `rig gone`, `rig other stop`, `rig ask start`, `rig wait state=running peers=0`, `rig read module leaflet "Seed swap on Monday"`, `rig read module poster "Bring two jars"`, `rig snap kept`.
- **Back together.** `rig other start`, `rig wait peers=1 90`.
- **Proof.** `steps.log` has each address and text. The address in `kept` isn't the one in `exchanged`, so it is another start of the node.

## Gotchas

- `read` asks for the page inside the frame, with `?__sandbox=1`. Without that, Freenet answers with its own page around it, which has none of the text.
- Two nodes on one computer say nothing about how fast or how surely data crosses the real Freenet.
- Not driven: River rooms, which Hurdling Cats uses. They are other contracts, on the same WebSocket.
