---
name: GetPerscharHeading
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# GetPerscharHeading

Reads the persistent character's stored heading in radians. Returns zero when unavailable.

```lua
GetPerscharHeading(perschar: Entity): number
```

## Parameters

- `perschar` (Entity): Live persistent character handle.

## Returns

Reads the persistent character's stored heading in radians. Returns zero when unavailable.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharHeading(PlayerPedId()))
```
