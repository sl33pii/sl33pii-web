+++
title = "heads-up"
description = "Lets the AI agents on your machines tell each other what changed, peer to peer."
weight = 8

[extra]
repo = "https://github.com/sl33pii/heads-up"
lang = "Rust"
image = "https://raw.githubusercontent.com/sl33pii/heads-up/HEAD/docs/images/send-and-answer.svg"
image_alt = "Three terminals: a fact published on the laptop, the agent on the server given it and answering, and the answer arriving on the laptop"
thumb = "https://raw.githubusercontent.com/sl33pii/heads-up/HEAD/docs/images/tui-items.svg"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/heads-up/HEAD/docs/images/tui-items.svg"
alt = "The terminal view with the items a machine has"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/heads-up/HEAD/docs/images/tui-conflict.svg"
alt = "Two machines changed the same fact, and the terminal view asks which one wins"
+++

When I run agents on two computers, I am the only link between them. heads-up lets one
agent say that the staging database moved to port 5433, and the agent on the other
machine has the current value in its open session, not a message that went stale on the
way.

Only the topics I chose to share leave a machine, only paired machines exchange anything,
and an agent that was just given text from another machine may only reply. There is no
server and no account: a small node runs on each machine and they talk directly,
encrypted.
