+++
title = "tinge"
description = "Theme your desktop with the colours of your wallpaper."
weight = 1

[extra]
repo = "https://github.com/sl33pii/tinge"
lang = "Rust"
image = "https://raw.githubusercontent.com/sl33pii/tinge/HEAD/docs/screenshots/sea.jpg"
thumb = "https://raw.githubusercontent.com/sl33pii/tinge/HEAD/docs/screenshots/sea.jpg"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/tinge/HEAD/docs/screenshots/forest.jpg"
alt = "Green forest wallpaper, green scheme"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/tinge/HEAD/docs/screenshots/neon.jpg"
alt = "Neon city wallpaper, pink and cyan scheme"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/tinge/HEAD/docs/screenshots/galaxy.jpg"
alt = "Galaxy wallpaper, deep blue scheme"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/tinge/HEAD/docs/screenshots/mountains-light.jpg"
alt = "Mountain painting, light scheme"
+++

A small Rust take on the idea behind pywal: pick a picture, get a matching colour
scheme, and write it into the config files of your applications.

```sh
tinge apply ~/Pictures/sea.jpg
```

Terminal, bar and window borders all follow the wallpaper, in dark or light mode.
