# serde-hkx CLI

The hkx and XML specifications are determined by Havok and will not change. They
are compatible with any version of the CLI.

## `extra_fmt`

It can output hkx, xml, json, toml, yaml.
(json will be used by [`d-merge`](https://github.com/SARDONYX-sard/d-merge)).

### Removed extra_fmt from 3.0.0

This is because the child library—originally developed for the patching tool—only uses JSON, XML, and HKX, and current primary development is taking place there.
(I forked it because Nemesis's variable constraints necessitated heavy use of Boxes, raising concerns about performance degradation.)

<https://github.com/SARDONYX-forks/d-merge-serde-hkx>
