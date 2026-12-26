---
name: GetPerscharCoords
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# GetPerscharCoords

Returns coordinates from the first available persistent character record, or a zero vector if neither record is present.

```lua
GetPerscharCoords(character: Entity): vector3
```

## Parameters

- `character` (Entity): Persistent character reference to resolve.

## Returns

The result representation is not known yet.

## Notes

Client only. Wait for a verified binding before invoking it. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharCoords(PlayerPedId()))
```
