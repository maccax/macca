---
name: GetScenarioBlockingAreaVolume
kind: native
category: TASK
status: stable
confidence: strong
---

# GetScenarioBlockingAreaVolume

Returns the volume identifier attached to a valid scenario blocking area. An unavailable area or attachment yields -1.

```lua
GetScenarioBlockingAreaVolume(blockingAreaId: integer): integer
```

## Parameters

- `blockingAreaId` (integer): Identifier of a scenario blocking area.

## Returns

Attached volume identifier, or -1 on lookup failure.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScenarioBlockingAreaVolume(0))
```
