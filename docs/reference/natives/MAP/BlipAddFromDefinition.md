---
name: BlipAddFromDefinition
kind: native
category: MAP
status: stable
confidence: strong
---

# BlipAddFromDefinition

Creates a blip from a definition containing a style and settings.

```lua
BlipAddFromDefinition(key: Hash): integer
```

## Parameters

- `key` (Hash): 32-bit lookup key.

## Returns

The ID of the map marker created from the definition.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(BlipAddFromDefinition(key))
```
