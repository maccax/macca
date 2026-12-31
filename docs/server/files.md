# Letting a file host send your files

Players download your server's files before they enter. Your server sends them by itself, up to three quarters of `network_fileBytesPerSecond` for everybody together, so that those who already
play keep a share: 12 MB per second by default. Forty players discovering 2 GB of maps at the same time would take nearly two hours.

A file host (a CDN, or storage with a public address) sends them faster than your machine, from closer to each player, and leaves your line to the game. Prices differ a lot from one host to the next: look at what they charge per gigabyte sent.

## Is it safe?

Yes. What the host holds is encrypted, and it never has the keys: they only go to a player your server has accepted. Every file is checked when it arrives: a damaged or changed file is thrown away and asked
again somewhere else. The list of your files is signed by your server, and always comes from it.

## First way: the host asks your server

The simplest. The host sits in front of your server, fetches each file once over the web, and keeps it. Your server's port has to be open in TCP too.

1. Create a distribution (a "pull zone", an "origin") whose origin is `http://<your server's address>:<port>`, over TCP.
2. Files never change once published: the answers say so (`Cache-Control: immutable`). Let the host follow them.
   Once the setting below is there, your server sends up to sixteen files at once to one address, instead of four.
3. In `config_sv.cfg`, with the address the host gave you, then restart the server:

   ```
   set web_contentMirrors "https://your-zone.example.com/content"
   ```

## Second way: you copy the folder

With storage that serves files over https. Copy what is inside `data/cache/send/objects`, keeping its folders, after each change of your resources. File names are fingerprints: a tool that only sends new files
(`rclone copy`, `aws s3 sync`) has little to do. With `rclone`, from the folder that holds `data`: `rclone copy data/cache/send/objects <your storage>:<folder>`. The address in `web_contentMirrors` is
the one that leads into that folder.

This way, your server needs nothing open in TCP (since 0.8.2): the small files, and those the host does not have, go through the port of the game.

```
set web_contentMirrors "https://files.example.com/my-server"
```

A file you have not copied yet is not a problem: players take it from your server.

## Several addresses

Up to four, separated by spaces, tried in order. Your server is always the last one: if every host fails, players download from it, as if there were none.

## Checking

`https://<address>/` followed by the first two characters of a file name in `data/cache/send/objects`, a `/`, then its full name, must download that file. Try it: when the address is wrong, nobody notices, since your server gives the
files in its place. Then join your server with a new player and look at the
host's own figures: they grow, and your server's traffic does not.
