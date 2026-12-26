---
name: GetMessageGroupEntry
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# GetMessageGroupEntry

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- messageGroup: message group hash
-- index: zero-based message index, strictly below the message count
print(GetMessageGroupEntry(messageGroup, index, true))
```
