---
name: NetworkResurrectLocalPlayer2
kind: native
category: NETWORK
status: experimental
confidence: probable
---

# NetworkResurrectLocalPlayer2

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a local player resurrection request as a single packed value. The request can change the single-player world.

```lua
NetworkResurrectLocalPlayer2(respawnData: bytes[96]): void
```

## Parameters

- `respawnData` (bytes[96]): Packed 96-byte resurrection request. It carries position, heading in radians, flags and optional references. The complete layout is not confirmed yet.

## Returns

No return value.

## Notes

The complete packed layout is not confirmed yet. No Lua construction example is available.

See also: NetworkResurrectLocalPlayer
