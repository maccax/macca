# The scripting API

The Lua functions a resource can use, on the client and on the server: [the list](../scripting/lua-api.md). The code is
in `crates/macca-resources`.

- Public names are in English, without "macca". Convars look like `domain_nameInCamelCase`.
- For now, a function can be renamed from one version to the next, without keeping the old name: the release notes say it. This will change once
  many resources rely on it.
- Still to do: give the API a version, that a resource can ask for in its manifest.
