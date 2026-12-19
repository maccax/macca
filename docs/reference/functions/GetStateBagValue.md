---
name: GetStateBagValue
kind: function
category: DATA
status: stable
confidence: verified
---

# GetStateBagValue

Reads a value of a state by its name.

```lua
GetStateBagValue(stateName: string, key: string): any
```

## Parameters

- `stateName` (string): The name of a state: 'player:3', 'entity:16777223' or 'global'.
- `key` (string): The key.

## Returns

The value, or nil.

## Notes

Client and server.

## Example

```lua
print(GetStateBagValue('player:3', 'job')) -- the same as Player(3).state.job
```

See also: SetStateBagValue, GetStateBagKeys
