---
name: IsGroupReferenceValid
kind: native
category: PED
status: experimental
confidence: strong
---

# IsGroupReferenceValid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the handle still resolves to an existing group.

```lua
IsGroupReferenceValid(group: Entity): boolean
```

## Parameters

- `group` (Entity): Game-issued group handle.

## Returns

Checks whether the handle still resolves to an existing group.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsGroupReferenceValid(group)
```
