---
name: GetPerscharHeading
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# GetPerscharHeading

Reads the persistent character's stored heading in degrees. Returns zero when unavailable.

```lua
GetPerscharHeading(perschar: Entity): number
```

## Parameters

- `perschar` (Entity): Live persistent character handle.

## Returns

Reads the persistent character's stored heading in degrees. Returns zero when unavailable.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A heading goes from 0 to 360: 0 is north, 90 west.

## Example

```lua
print(GetPerscharHeading(PlayerPedId()))
```
