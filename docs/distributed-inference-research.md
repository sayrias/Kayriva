# Distributed inference research (21 December 2026)

Question: does an open-source project already split one model across several remote servers, so Kayriva could reuse it instead of building its own?

Method: web searches on 21 December 2026. The findings below come from search summaries of third-party pages, not from reading each project's source or running it. Treat feature and status claims as unverified until you check the project's own repository.

## What exists

| Project | Approach | Fit for "several remote servers over the internet" |
| --- | --- | --- |
| [Petals](https://github.com/bigscience-workshop/petals) (MIT) | Layers of a Hugging Face Transformers model are hosted by volunteer peers; activations hop peer to peer over the internet. | Closest to the idea, and it is built for the internet. Uses Transformers weights, not GGUF, and the summaries list Llama/Mixtral/Falcon families; support for current models was not confirmed. Reported speed is a few tokens/s. |
| [exo](https://github.com/exo-explore/exo) | Peer-to-peer cluster that partitions a model by each node's memory; MLX on Apple Silicon, tinygrad elsewhere; OpenAI-style API. | Aimed at devices on one local network (optionally Thunderbolt/RDMA). Not a fit for rented GPUs behind tunnels. |
| llama.cpp RPC (`rpc-server` + `--rpc`) | Layer split across hosts over raw TCP; GGUF; mixed backends. | Same file format Kayriva already uses. Decode needs a network round trip per token, so it wants a fast private link. **No authentication or encryption; memory-safety advisories exist.** |
| [prima.cpp](https://arxiv.org/) | llama.cpp-derived, pipelined-ring parallelism and a scheduler for slow, mixed home clusters. | Research code; targets Wi-Fi/home clusters, not rented servers. |
| distributed-llama | Lightweight multi-device runtime for weak edge devices. | Edge hobbyist use; limited ecosystem. |
| GPUStack | Cluster manager around vLLM / llama-box with a UI. | Good for a team-owned cluster; it is a platform you would run, not a library to embed. |
| LocalAI | OpenAI-compatible gateway over several backends. | Not a tensor-sharding engine. |

Conclusion: projects exist, but none combines (a) GGUF, (b) rented servers reachable only over HTTPS tunnels, and (c) management from a desktop app. The closest reusable piece is llama.cpp RPC, so Kayriva orchestrates it rather than writing a new engine. Petals is the one project designed for the open internet; it would be a separate integration and was not evaluated further here.

## Security consequence for design

- The RPC protocol is unauthenticated and unencrypted. It must never be reachable from the public internet.
- Quick tunnels such as `trycloudflare.com` carry HTTP, not raw TCP, so RPC does not work through them anyway.
- Therefore Kayriva's cluster mode only accepts loopback, private-range or CGNAT (`100.64.0.0/10`, used by Tailscale) IP literals. There is deliberately no option to allow public addresses.
- Google Colab instances cannot reach each other on a private network, so cluster mode is not offered for Colab.

## Speed expectations (reasoning, not measurements)

Pipeline splitting adds capacity, not speed. Every generated token passes through every host in turn, so the per-token cost grows with the number of hosts and the link latency. A 10 GbE LAN or same-datacenter private network is the realistic case. Kayriva has not measured this on real multi-host hardware.

## Two modes Kayriva offers

- **System B, server pool:** many saved servers, each running its own whole model. Team profiles can target different servers and run in parallel. No layer-split latency.
- **System A, private-network cluster:** one GGUF split over several hosts on a private network using llama.cpp RPC, started and stopped from the app.

## Google Colab hardware (secondary; Colab is no longer the focus)

Google does not publish a fixed rate table; consumption varies. Third-party measurements summarised by search:

| GPU | VRAM | Approx. compute units / hour |
| --- | ---: | ---: |
| T4 | ~15–16 GB | ~1.1–1.6 |
| L4 | ~22–24 GB | ~3 |
| A100 | 40 or 80 GB | ~6.8–12.8 |
| H100 / G4 class | 80–96 GB | ~18+ (Pro+) |

System RAM was reported as roughly 13–53 GB (up to ~84 GB with high-RAM) and disk around 226–236 GB, wiped when the runtime ends. With 200 units, a 3 units/hour L4 gives roughly 65 hours; the figures are estimates, so check the Colab usage page.

## Changelog

- **2026-12-21 — Initial record:** Survey of existing distributed-inference projects, the RPC security finding, design consequences for Kayriva's two modes, and Colab hardware estimates.
