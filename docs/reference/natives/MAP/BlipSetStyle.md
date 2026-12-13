---
name: BlipSetStyle
kind: native
category: MAP
status: experimental
confidence: strong
---

# BlipSetStyle

Selects the style used by a marker and reports acceptance.

```lua
BlipSetStyle(blip: integer, styleHash: Hash): boolean
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.
- `styleHash` (Hash): Name key of a map marker style. Observed examples include 0xC8A4C90E.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only.
