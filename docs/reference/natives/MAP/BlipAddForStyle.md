---
name: BlipAddForStyle
kind: native
category: MAP
status: stable
confidence: strong
---

# BlipAddForStyle

Creates a marker from a map style and returns its handle.

```lua
BlipAddForStyle(styleHash: Hash): integer
```

## Parameters

- `styleHash` (Hash): Name key of a map marker style. Common examples include 0x21CC972F, 0xCD9E909B, 0xC8A4C90E, 0x98448C8D, 0xFA79D23F, 0xD5287ECC, 0x35FA3557, 0x00000000, 0x6CD4A9AF, 0x2B45265C, 0xDE4F6F5C, 0xF4FC8F9A.

## Returns

A handle for the new map marker.

## Notes

Client only. Tried in the game on 24/12/2026. An unknown name is accepted without a word: check yours in [values.md](../../values.md).

## Example

```lua
print(BlipAddForStyle(styleHash))
```

See also: DoesBlipExist, RemoveBlip, BlipAddModifier, SetBlipSprite
