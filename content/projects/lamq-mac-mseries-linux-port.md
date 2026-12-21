+++
title = "lamq-mac-mseries-linux-port"
description = "Run LookAtMyQuant packed models on the GPU of an M-series Mac running Linux."
weight = 9

[extra]
repo = "https://github.com/sl33pii/lamq-mac-mseries-linux-port"
lang = "Shell"
+++

A set of patches that lets llama.cpp run LookAtMyQuant packed models, such as
Qwen4-35B-A3B, on the GPU of an M-series Mac running Linux, through Vulkan. 3.5 GB
of weights stay on the GPU and the experts each token needs are read from flash.

On my M3 Pro with 18 GB of RAM, Qwen4-35B-A3B generates about 6 tokens per second.
