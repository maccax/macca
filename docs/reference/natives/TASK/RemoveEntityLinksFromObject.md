---
name: RemoveEntityLinksFromObject
kind: native
category: TASK
status: experimental
confidence: verified
---

# RemoveEntityLinksFromObject

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
