---
name: GetBlockingOfNonTemporaryEvents
kind: native
category: PED
status: stable
confidence: strong
---

# GetBlockingOfNonTemporaryEvents

Tells whether ambient events are blocked for the ped, by the setting or by the task it runs.

```lua
GetBlockingOfNonTemporaryEvents(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped to inspect.

## Returns

True when blocking is enabled.

## Notes

Client only. Tried in game on 24/12/2026: true after SetBlockingOfNonTemporaryEvents; back to false when the block came from a task and another task replaced it.

## Example

```lua
print(GetBlockingOfNonTemporaryEvents(PlayerPedId()))
```

See also: SetBlockingOfNonTemporaryEvents, TaskSetBlockingOfNonTemporaryEvents
