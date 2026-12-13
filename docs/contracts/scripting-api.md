# The scripting API

The Lua functions a resource can use, on the client and on the server: [the list](../scripting/lua-api.md). The code is
in `crates/macca-resources`.

- Public names are in English, without "macca". Convars look like `domain_nameInCamelCase`.
- A function never disappears: it becomes deprecated, and the console says so.
- Still to do: give the API a version, that a resource can ask for in its manifest.
