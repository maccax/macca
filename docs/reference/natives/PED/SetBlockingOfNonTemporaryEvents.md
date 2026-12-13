---
name: SetBlockingOfNonTemporaryEvents
kind: native
category: PED
status: stable
confidence: strong
---

# SetBlockingOfNonTemporaryEvents

Controls whether ambient events can interrupt the ped’s assigned task.

```lua
SetBlockingOfNonTemporaryEvents(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `enabled` (boolean): true blocks reactions to ambient events, false allows them.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetBlockingOfNonTemporaryEvents(PlayerPedId(), true)
```

See also: GetScriptTaskStatus, SetPedKeepTask
