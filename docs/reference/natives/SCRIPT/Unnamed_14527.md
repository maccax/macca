---
name: Unnamed_14527
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_14527

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Classifies a value against two category limits. Returns 6 below the lower limit, 4 within the inclusive interval and 0 above it.

```lua
Unnamed_14527(categoryIndex: integer, value: uint32): uint32
```

## Parameters

- `categoryIndex` (integer): Category selected by its integer index. Seen in the game: 12, 11, 4.
- `value` (uint32): Unsigned value compared to both limits of the selected category.

## Returns

6 below the range, 4 inside the range, 0 above it.

## Notes

Experimental client call. The client has no matching result marker. This call discards the result.

Nobody knows its real name yet: `Unnamed_14527` is a placeholder. An idea? Open an issue.
