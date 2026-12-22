---
name: RemoveObjectLinksByEnd
kind: native
category: TASK
status: experimental
confidence: strong
---

# RemoveObjectLinksByEnd

Removes links associated with the first or last end of the object.

```lua
RemoveObjectLinksByEnd(linkOwner: Entity, memberFilter: integer): void
```

## Parameters

- `linkOwner` (Entity): Entity whose links are being queried or changed.
- `memberFilter` (integer): Zero selects the first level. A nonzero low word selects the last.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RemoveObjectLinksByEnd(linkOwner, memberFilter)
```
