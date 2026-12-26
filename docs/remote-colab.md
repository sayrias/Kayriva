# Remote GPU / Google Colab guide

Kayriva can connect its main chat workspace—including project file tools, web research, MCP tools, plan mode and vision attachments—to an OpenAI-compatible remote GPU server without downloading large model weights onto your computer.

## Quick start with Google Colab

1. Upload [colab/Kayriva_Remote_GPU_Server.ipynb](../colab/Kayriva_Remote_GPU_Server.ipynb) to Google Colab.
2. In Colab, open **Runtime → Change runtime type** and choose a GPU (**H100**, **A100**, **L4**, or **T4**).
3. Run Cell 1 to inspect your detected GPU and VRAM recommendations.
4. Configure Cell 2 (`ENGINE`: `vllm` or `llama_cpp`, `MODEL_PRESET` or `CUSTOM_MODEL`, `MAX_MODEL_LEN`, `TUNNEL_PROVIDER`). Optional `HF_TOKEN` and `NGROK_AUTHTOKEN` are read exclusively from **Colab Secrets**.
5. Run Cell 3 to start the authenticated server (`127.0.0.1:8000` with a random per-session Bearer key) and expose it via an HTTPS tunnel (`trycloudflare.com` or `ngrok`).
6. Run Cell 4 and copy the single-line JSON connection card.
7. In Kayriva, open **Settings → General**, select **Remote GPU / Google Colab** as the backend, click **Paste Colab snippet**, optionally click **Test connection**, and click **Save**.

## Recommended GPU tiers

| Colab GPU | VRAM | Suggested models |
| --- | ---: | --- |
| **H100 / A100 80GB** | ~80 GiB | `Llama-3.3-70B-Instruct` (AWQ/FP8), `Qwen2.5-72B-Instruct-AWQ`, `Qwen3-Coder-30B-A3B-Instruct` |
| **A100 40GB** | ~40 GiB | `Qwen3-32B-AWQ`, `Qwen2.5-Coder-32B-Instruct-AWQ`, `Qwen3-Coder-30B-A3B-Instruct` |
| **L4** | ~24 GiB | `Qwen3-32B-AWQ`, `Qwen2.5-Coder-32B-Instruct-AWQ`, `Qwen2.5-Coder-14B-Instruct` |
| **T4** | ~16 GiB | `Qwen2.5-Coder-14B-Instruct-AWQ`, `Qwen3-8B`, `Qwen3.5-9B` (GGUF Q4) |

## Security and privacy boundaries

- **HTTPS required:** Non-loopback endpoints must use HTTPS. HTTP is allowed only for loopback (`127.0.0.1`, `::1`, `localhost`). Redirects, embedded URL credentials, query parameters and environment proxy inheritance are disabled.
- **RAM-only session keys:** Pasting a Colab snippet stores the per-session API key in memory only. It is never written to `runtime/settings.json` or logs, and clears when Kayriva closes.
- **Optional environment variable:** For persistent servers, set an environment variable (for example `KAYRIVA_REMOTE_API_KEY`) and save only its **name** in Kayriva settings.
- **Offline mode:** Enabling offline mode blocks all non-loopback remote GPU requests.
- **External data flow:** Prompts, tool results and attachments sent while the Remote GPU backend is active leave your computer and go to the configured remote server.
- **Colab limits:** Google Colab disconnects idle sessions and enforces its own usage quotas and Terms of Service. Always stop the notebook runtime when finished.

## Thin Remote Agent (Colab + any Linux GPU server)

Instead of editing model names inside a notebook, you can run **`remote_agent/kayriva_remote_agent.py`** (stdlib-only Python 3.10+) and manage everything from inside Kayriva:

- **Google Colab:** Upload `remote_agent/kayriva_remote_agent.py` to `/content/kayriva_remote_agent.py` (or pass `AGENT_SOURCE_URL`), open [colab/Kayriva_Remote_GPU_Server.ipynb](../colab/Kayriva_Remote_GPU_Server.ipynb), and run its single cell.
- **RunPod / Vast.ai / Lambda / self-hosted Linux GPU server:**

  ```bash
  python3 remote_agent/kayriva_remote_agent.py --tunnel cloudflare --allow-root /workspace
  ```

  If you already terminate HTTPS via a reverse proxy (Caddy/Nginx/Cloudflare Zero Trust), pass `--tunnel none --public-url https://gpu.example.com`.

Once you paste the printed JSON connection card into **Kayriva → Settings → General → Remote GPU**, you can inspect remote GPU/VRAM/disk, browse allowed remote folders, download catalog models directly onto the remote server (zero local disk/bandwidth), and load/unload `vLLM` or `llama.cpp` models from the app.

## Wave 3 — Zero-upload Colab, Multi-Server Pool (System B), and Private-Network RPC Cluster (System A)

- **Zero-upload Colab notebook:** `remote_agent/kayriva_remote_agent.py` is embedded inside `colab/Kayriva_Remote_GPU_Server.ipynb` (compressed via `zlib + base64`) by running `python3 remote_agent/build_colab_notebook.py`. No manual file upload is needed on Colab.
- **Auto-install & diagnostics:** On first load, missing `vllm` or `llama-cpp-python[server]` packages are installed automatically while `/kayriva/v1/status` reports `phase` (`installing` / `starting` / `ready` / `failed`), `last_error` and `log_tail`.
- **System B — Multi-server pool:** Save multiple remote server profiles under **Settings → General → Remote GPU → Saved servers**. Session API keys are stored **in RAM per server** (never written to disk). Team profiles under **Settings → Team** can target different saved servers so separate models run in parallel with zero layer-split latency.
- **System A — Private-network `llama.cpp` RPC cluster:** Split a single GGUF across multiple machines on a **loopback, private LAN, or Tailscale (`100.64.0.0/10`)** network. The RPC protocol is unauthenticated and unencrypted, so public IP addresses and hostnames are strictly refused. Requires `llama-server` and `rpc-server` compiled with `-DGGML_RPC=ON` (pass `--llama-bin-dir <build>/bin`). See [distributed-inference-research.md](distributed-inference-research.md) for the full design rationale.

## Changelog

- **2026-12-21 — Initial guide:** Documented the `backend = "remote"` workflow, `colab/Kayriva_Remote_GPU_Server.ipynb`, GPU VRAM tiers, and security/privacy boundaries.
- **2026-12-21 — Thin Remote Agent:** Added instructions for `remote_agent/kayriva_remote_agent.py` (Google Colab 1-cell launcher + generic Linux GPU servers such as RunPod, Vast.ai, Lambda, or self-hosted) and in-app remote download/load/unload management.
- **2026-12-21 — Wave 3 (embedded Colab, server pool, private RPC cluster):** Documented the zero-upload embedded Colab notebook, auto-install + `last_error` reporting, multi-server pool with parallel team profiles, and private-network `llama.cpp` RPC cluster mode.
