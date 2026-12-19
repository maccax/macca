---
name: RemoveCoverPoint
kind: native
category: TASK
status: stable
confidence: strong
---

# RemoveCoverPoint

Removes a scripted cover point.

```lua
RemoveCoverPoint(coverId: integer): void
```

## Parameters

- `coverId` (integer): Script identifier of an existing cover point.

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. Remove a cover point belonging to the active script. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveCoverPoint(0)
```
