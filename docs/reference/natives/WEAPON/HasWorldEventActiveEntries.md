---
name: HasWorldEventActiveEntries
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# HasWorldEventActiveEntries

Checks whether any event entry has an active state.

```lua
HasWorldEventActiveEntries(event: bytes[16]): boolean
```

## Parameters

- `event` (bytes[16]): Sixteen-byte event instance reference.

## Returns

Checks whether any event entry has an active state.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
HasWorldEventActiveEntries(event)
```
