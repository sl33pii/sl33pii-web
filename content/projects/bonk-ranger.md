+++
title = "bonk-ranger"
description = "A ranger-inspired mode for Lem: preview columns for the directory buffer."
weight = 4

[extra]
repo = "https://github.com/sl33pii/bonk-ranger"
lang = "Common Lisp"
image = "https://raw.githubusercontent.com/sl33pii/bonk-ranger/HEAD/img/demo.gif"
thumb = "https://raw.githubusercontent.com/sl33pii/bonk-ranger/HEAD/img/text.png"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/bonk-ranger/HEAD/img/text.png"
alt = "Three columns: parent directory, listing, preview"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/bonk-ranger/HEAD/img/image.png"
alt = "A PNG drawn in the preview"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/bonk-ranger/HEAD/img/archive.png"
alt = "The files inside a tar.gz"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/bonk-ranger/HEAD/img/pdf.png"
alt = "The first page of a PDF"
+++

Put the cursor on an entry in a directory buffer and a column on the right shows what
is inside: text with syntax colours, images, the first page of a PDF, archive listings
and media info. A column on the left shows the parent directory.

It is one Lisp file and nothing in Lem is patched.
