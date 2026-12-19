---
name: Unnamed_15430
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# Unnamed_15430

Collects a selected property of a dynamic entity into an output record of at least 40 bytes.

```lua
Unnamed_15430(entity: Entity, selector: uint32, recordOut: output buffer (40 bytes minimum)): boolean
```

## Parameters

- `entity` (Entity): World entity reference.
- `selector` (uint32): Code selecting an entry, mode or field. Observed literals include -1.08327e+06f, HUMAN_RIGHT_HAND (0xE4B1CF68), HUMAN_DUFFLE_BACK (0x831E3BE5), 0xC1F58EBE, 0x8824E6E8.
- `recordOut` (output buffer (40 bytes minimum)): Writable caller-owned record storage.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15430` is a placeholder. An idea? Open an issue.
