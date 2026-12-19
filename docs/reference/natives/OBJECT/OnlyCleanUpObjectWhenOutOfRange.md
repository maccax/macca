---
name: OnlyCleanUpObjectWhenOutOfRange
kind: native
category: OBJECT
status: stable
confidence: strong
---

# OnlyCleanUpObjectWhenOutOfRange

Delays automatic cleanup of the object until it is out of range.

```lua
OnlyCleanUpObjectWhenOutOfRange(object: Object): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
OnlyCleanUpObjectWhenOutOfRange(object)
```
