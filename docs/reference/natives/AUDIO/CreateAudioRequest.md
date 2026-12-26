---
name: CreateAudioRequest
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# CreateAudioRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates an audio request and returns a managed reference. Check the result before use.

```lua
CreateAudioRequest(requestKey: Hash, payload: int64, selector: integer, optionA: boolean, optionB: boolean): int64
```

## Parameters

- `requestKey` (Hash): Audio request key.
- `payload` (int64): Additional data, zero observed.
- `selector` (integer): Request selector, zero observed.
- `optionA` (boolean): First option, usually off.
- `optionB` (boolean): Second option, usually on. Enabling both adds a check.

## Returns

Creates an audio request and returns a managed reference. Check the result before use.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- requestKey: audio request key
-- payload: additional data, zero observed
-- selector: request selector, zero observed
print(CreateAudioRequest(requestKey, payload, selector, true, true))
```
