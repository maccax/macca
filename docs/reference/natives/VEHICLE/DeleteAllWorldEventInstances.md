---
name: DeleteAllWorldEventInstances
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# DeleteAllWorldEventInstances

Deletes registered world event instances.

```lua
DeleteAllWorldEventInstances(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DeleteAllWorldEventInstances()
```
