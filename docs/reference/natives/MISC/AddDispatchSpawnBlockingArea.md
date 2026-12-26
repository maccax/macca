---
name: AddDispatchSpawnBlockingArea
kind: native
category: MISC
status: stable
confidence: strong
---

# AddDispatchSpawnBlockingArea

Creates a dispatch spawn exclusion from a volume. Failure can return -1.

```lua
AddDispatchSpawnBlockingArea(volume: integer): integer
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

Exclusion slot 0-15, or -1 when the volume does not exist or a full slot table.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Macca removes the area when your resource stops.

## Example

```lua
print(AddDispatchSpawnBlockingArea(0))
```
