---
name: RemoveObjectLinksByEnd
kind: native
category: TASK
status: experimental
confidence: strong
---

# RemoveObjectLinksByEnd

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
RemoveObjectLinksByEnd(linkOwner, memberFilter)
```
