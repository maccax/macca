---
name: SetStateBagValue
kind: function
category: DATA
status: stable
confidence: verified
---

# SetStateBagValue

Writes a value of a state by its name.

```lua
SetStateBagValue(stateName: string, key: string, value: any, replicated: boolean): void
```

## Parameters

- `stateName` (string): The name of a state: 'player:3', 'entity:16777223' or 'global'.
- `key` (string): The key.
- `value` (any): The value; nil removes the key.
- `replicated` (boolean): true for everyone, false for this side only.

## Returns

No return value.

## Notes

Client and server. The same rules as Player and Entity.

## Example

```lua
SetStateBagValue('player:3', 'job', 'police', true)
```

See also: GetStateBagValue, Player, Entity
