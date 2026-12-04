# Native integration

Native build generation starts in Rusto milestone 3. This directory does not
contain a working Android or iOS project yet. App metadata in Rusto.toml will be
applied by that pipeline; it is not applied by plain cargo run.

Future generated sources belong in native/generated/ (ignored by Git).
Keep user-maintained native sources separate from that generated directory.
