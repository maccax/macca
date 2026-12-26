---
name: PostStyledUiMessage
kind: native
category: HUD
status: experimental
confidence: strong
---

# PostStyledUiMessage

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Builds an information or warning message and returns an ID made from the first two words.

```lua
PostStyledUiMessage(high: uint32, low: uint32, items: bytes[40], style: Hash): int64
```

## Parameters

- `high` (uint32): High half of the ID.
- `low` (uint32): Low half of the ID.
- `items` (bytes[40]): Five eight-byte pairs, each with a value and a flag.
- `style` (Hash): One of six recognized values, otherwise a fallback is used.

## Returns

Builds an information or warning message and returns an ID made from the first two words.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
PostStyledUiMessage(high, low, items, style)
```
