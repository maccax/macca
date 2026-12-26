---
name: SetObjectIsStolen
kind: native
category: OBJECT
status: experimental
confidence: verified
---

# SetObjectIsStolen

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
SetObjectIsStolen(object, stolen)
```
