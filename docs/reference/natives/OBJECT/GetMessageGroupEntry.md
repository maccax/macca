---
name: GetMessageGroupEntry
kind: native
category: OBJECT
status: stable
confidence: strong
---

# GetMessageGroupEntry

Copies the requested message data into the output block and reports success.

```lua
GetMessageGroupEntry(messageGroup: Hash, index: integer, option: boolean): (boolean, bytes[136])
```

## Parameters

- `messageGroup` (Hash): Message group hash.
- `index` (integer): Zero-based message index, strictly below the message count.
- `option` (boolean): Content copy option.

## Returns

- `result` (boolean): Copies the requested message data into the output block and reports success.
- `output` (bytes[136]): 136-byte output buffer for message data.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, output = GetMessageGroupEntry(messageGroup, 0, true)
print(result, output)
```
