# Freenet node module verification map

This directory is the maintained source for verifying what other modules get from `freenet_node_module`. Read this page before driving it, then use the file of the feature as the recipe.

## Baseline preconditions

- `rig` stands for `.claude/skills/verify-freenet-module/rig`, run from the root of the repository.
- `rig build`, then `rig start`: a Logos daemon with the module and the calling module `freenet_node_test_caller`, and a second Freenet node, "the other node". The module's node doesn't run yet, and will find the other one.
- `rig doctor` finds nothing wrong.

## Driving conventions

- `rig follow <feature>` runs every command in backticks that starts with `rig`, up to the feature's Gotchas, in order, until one fails. So each such command there must be complete.
- Give each feature a fresh run, or follow them within one run in the order below. `endings` comes last, because it leaves the other node stopped.
- Stop at the first failure, look at `rig snap failed` and the logs, then `rig stop`.

## Proof and skip reporting

- `steps.log` has every command with its output. Read it, and the snapshots that the recipe's Proof names.
- Report what could not be reached with the command that failed. Never weaken a journey to make it pass.
- Say which sub-features were not driven. Each file's Gotchas lists the ones that its recipe leaves out.

## Feature entry contract

Each file starts with a title and one paragraph on what the module gets. Then it has exactly four H2 sections: `Sub-features`, `How to get to it (user POV)`, `Driving it with rig` and `Gotchas`.

## Features

- [Without a network](./no-network.md): the problem in words, stopping the tries, and running once there is a network.
- [Start and stop](./start-and-stop.md): who may ask, the address, the version, the event, and nothing left after a stop.
- [Store and fetch data](./store-and-fetch.md): to another node and back, new versions, and still there after a restart.
- [Unloading and crashes](./endings.md): no node left behind, and the same data after coming back.
