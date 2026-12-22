---
name: GetEntityRadioGenreHash
kind: native
category: PED
status: stable
confidence: strong
---

# GetEntityRadioGenreHash

Returns the genre hash of the radio associated with the entity, or the unspecified genre.

```lua
GetEntityRadioGenreHash(entity: Entity): Hash
```

## Parameters

- `entity` (Entity): Live entity handle.

## Returns

Returns the genre hash of the radio associated with the entity, or the unspecified genre.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityRadioGenreHash(PlayerPedId()))
```
