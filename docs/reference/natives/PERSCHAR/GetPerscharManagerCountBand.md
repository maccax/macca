---
name: GetPerscharManagerCountBand
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# GetPerscharManagerCountBand

Returns 2 when the count exceeds one, 0 when it is zero, and 1 otherwise, including when the persistent-character manager is unavailable.

```lua
GetPerscharManagerCountBand(): uint32
```

## Returns

0 for an empty manager, 2 for a count above one, and 1 otherwise.

## Notes

Client only. The client has no matching result marker. This call discards the result. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharManagerCountBand())
```

See also: IsPerscharManagerCountAboveOne
