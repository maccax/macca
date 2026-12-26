---
name: RemoveEntityLinksFromObject
kind: native
category: TASK
status: stable
confidence: verified
---

# RemoveEntityLinksFromObject

Removes the object's links to the target, including links in its secondary list if present.

```lua
RemoveEntityLinksFromObject(linkOwner: Entity, target: Entity): void
```

## Parameters

- `linkOwner` (Entity): Entity whose links are being queried or changed.
- `target` (Entity): Live target entity.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- crate, car: an object of your script and what it is linked to
RemoveEntityLinksFromObject(crate, car)
```
