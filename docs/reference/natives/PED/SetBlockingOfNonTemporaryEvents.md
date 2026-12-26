---
name: SetBlockingOfNonTemporaryEvents
kind: native
category: PED
status: stable
confidence: strong
---

# SetBlockingOfNonTemporaryEvents

Keeps a ped on the task given by the script: ambient events no longer interrupt it. The setting stays through the next tasks, until it is set to false.

```lua
SetBlockingOfNonTemporaryEvents(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `enabled` (boolean): true blocks reactions to ambient events, false allows them.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Tried in game on 24/12/2026: the block holds after another task is given. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetBlockingOfNonTemporaryEvents(PlayerPedId(), true)
```

See also: GetBlockingOfNonTemporaryEvents, TaskSetBlockingOfNonTemporaryEvents, GetScriptTaskStatus, SetPedKeepTask
