---
name: IsPedAimingFromCover
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedAimingFromCover

Returns false on this version.

```lua
IsPedAimingFromCover(): boolean
```

## Returns

Always false on this version.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedAimingFromCover())
```
