---
name: SetObjectIsStolen
kind: native
category: OBJECT
status: stable
confidence: verified
---

# SetObjectIsStolen

Marks an eligible object as stolen or clears that mark. Some objects ignore the command.

```lua
SetObjectIsStolen(object: Entity, stolen: boolean): void
```

## Parameters

- `object` (Entity): World object to check.
- `stolen` (boolean): True to mark the object as stolen, false to remove the mark.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- crate: an object of your script
SetObjectIsStolen(crate, true)
```
