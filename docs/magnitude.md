# Magnitude (`magnitudedev/magnitude`) local engine guide

[Magnitude](https://github.com/magnitudedev/magnitude) is an Apache 2.0, Rust-based local inference engine that profiles your hardware and dynamically tiers model weights across GPU, system RAM and NVMe SSD. It exposes an OpenAI-compatible loopback API at `http://127.0.0.1:10100`.

Kayriva does **not** automatically download or install third-party runtimes. You install and start Magnitude yourself, then select it inside Kayriva.

## Installation and startup

On **Linux / macOS** (Windows users can run Magnitude under WSL):

```bash
npm install -g @magnitudedev/cli
magnitude setup
magnitude serve
```

Optional Docker alternative on Linux:

```bash
docker run -d --name magnitude -p 10100:10100 -v magnitude:/data magnitudedev/magnitude
```

## Sharing Kayriva's GGUF models with Magnitude

To reuse models already downloaded in Kayriva without duplicating files:

```bash
magnitude models folders add "/path/to/your/Kayriva/models"
```

## Connecting Kayriva to Magnitude

1. Start `magnitude serve` (default URL: `http://127.0.0.1:10100`).
2. In Kayriva, open **Settings → General**.
3. Set **Backend** to **Magnitude (Local)**.
4. Click **Check & list models** to query `GET /health` and `GET /inference/v1/models`.
5. Pick a discovered model and click **Save**.

## API endpoints used

- Health check: `GET /health`
- Model discovery: `GET /inference/v1/models`
- Chat & tool-calling stream: `POST /inference/v1/chat/completions`

Because Magnitude runs on loopback (`127.0.0.1`), inference stays local and continues to work with Kayriva's offline mode enabled.

## Verification note

- Integration in this repository is verified with mocked HTTP transports simulating Magnitude's documented `http://127.0.0.1:10100/inference/v1` API (`src/tests/test_remote_colab.py`). Live throughput and hardware kernel tuning depend on your installed Magnitude build and device hardware.

## Changelog

- **2026-12-21 — Initial guide:** Documented Magnitude (`magnitudedev/magnitude`) setup, GGUF folder sharing, API endpoints, Kayriva configuration and verification scope.
