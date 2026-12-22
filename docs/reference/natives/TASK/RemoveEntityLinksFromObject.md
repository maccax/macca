---
name: RemoveEntityLinksFromObject
kind: native
category: TASK
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
RemoveEntityLinksFromObject(linkOwner, target)
```
