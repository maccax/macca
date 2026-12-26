---
name: NetworkTryAccessCurrentTunableBool
kind: native
category: OBJECT
status: experimental
confidence: verified
---

# NetworkTryAccessCurrentTunableBool

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a boolean network setting in the current context and returns the supplied fallback if it is missing.

```lua
NetworkTryAccessCurrentTunableBool(tunableHash: Hash, fallbackBool: boolean): boolean
```

## Parameters

- `tunableHash` (Hash): Network setting hash without the context key.
- `fallbackBool` (boolean): Value to return when the key is unavailable.

## Returns

Reads a boolean network setting in the current context and returns the supplied fallback if it is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
NetworkTryAccessCurrentTunableBool(tunableHash, fallbackBool)
```
