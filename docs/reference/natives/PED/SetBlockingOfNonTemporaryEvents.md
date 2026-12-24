---
name: SetBlockingOfNonTemporaryEvents
kind: native
category: PED
status: stable
confidence: strong
---

# SetBlockingOfNonTemporaryEvents

Controls whether ambient events can interrupt the ped's assigned task.

```lua
SetBlockingOfNonTemporaryEvents(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `enabled` (boolean): true blocks reactions to ambient events, false allows them.

## Returns

No return value.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetBlockingOfNonTemporaryEvents(PlayerPedId(), true)
```

See also: GetScriptTaskStatus, SetPedKeepTask
