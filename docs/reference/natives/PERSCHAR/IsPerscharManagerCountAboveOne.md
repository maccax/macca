---
name: IsPerscharManagerCountAboveOne
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# IsPerscharManagerCountAboveOne

Tests whether the persistent-character manager's count is greater than one.

```lua
IsPerscharManagerCountAboveOne(): boolean
```

## Returns

True if the persistent-character manager's count is greater than one.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPerscharManagerCountAboveOne())
```

See also: GetPerscharManagerCountBand
