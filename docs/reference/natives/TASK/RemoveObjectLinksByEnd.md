---
name: RemoveObjectLinksByEnd
kind: native
category: TASK
status: stable
confidence: strong
---

# RemoveObjectLinksByEnd

Removes links associated with the first or last end of the object.

```lua
RemoveObjectLinksByEnd(linkOwner: Entity, memberFilter: integer): void
```

## Parameters

- `linkOwner` (Entity): Entity whose links are being queried or changed.
- `memberFilter` (integer): 0: the first end. Any other number (on its 16 low bits): the last one.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- crate: an object of your script
RemoveObjectLinksByEnd(crate, 0)
```
