---
name: Unnamed_14299
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# Unnamed_14299

Sets the RGB color of a photo-mode light. The three channels are rounded and saturated to bytes and alpha is fixed at 255.

```lua
Unnamed_14299(slot: uint32, color: vector3): void
```

## Parameters

- `slot` (uint32): Live photo-mode light slot. Use an index below the current light count. The accessor has no bounds check.
- `color` (vector3): Normalized red, green and blue components, conventionally 0 through 1. Alpha is set to 1 before packing.

## Returns

No return value.

Nobody knows its real name yet: `Unnamed_14299` is a placeholder. An idea? Open an issue.
