# High-capacity model catalog

Verified **4 November 2026**. The catalog now contains **183 variants, 84 named families and 18 brands**. The previous 141 entries were preserved exactly. This change adds **42 single-file GGUF variants from 13 families**, extending the parameter range to **141B**. These are additional choices for high-memory machines, not recommendations for a 6 GB GPU or proof of measured inference quality.

## Selection and verified identity

Metadata was retrieved from Hugging Face's public model API with `blobs=true`. Every added artifact has an actual filename, exact byte count, LFS SHA-256 and immutable repository commit. The original publishers' model cards were inspected for family identity, model architecture, advertised task capabilities and license names. GGUF architecture identifiers were checked against the [packaged llama.cpp b11412 registry](https://github.com/ggml-org/llama.cpp/blob/b11412/src/llama-arch.cpp): `llama`, `qwen2`, `qwen3next`, `gpt-oss`, `command-r`, `glm4moe`, `qwen35moe`, `nemotron_h_moe`.

A registry match and a public artifact identity are metadata compatibility evidence. They do not prove that every tensor, quantization, GPU backend, tool template or device memory configuration has been exercised. No model weights were downloaded, no new inference benchmark was run, and no source repository or release was published.

| Family | Parameters | Variants | Weight range, decimal GB | Original publisher |
| --- | ---: | ---: | ---: | --- |
| Llama 3.3 · 70B Instruct | 70B | 5 | 19.431–49.950 | [Model card](https://huggingface.co/meta-llama/Llama-3.3-70B-Instruct) |
| Llama 3.1 · 70B Instruct | 70B | 3 | 24.119–42.520 | [Model card](https://huggingface.co/meta-llama/Meta-Llama-3.1-70B-Instruct) |
| Qwen2.5 · 72B Instruct | 72B | 4 | 29.339–47.416 | [Model card](https://huggingface.co/Qwen/Qwen2.5-72B-Instruct) |
| Qwen3 Next · 80B-A3B Instruct | 80B | 4 | 26.211–48.506 | [Model card](https://huggingface.co/Qwen/Qwen3-Next-80B-A3B-Instruct) |
| Qwen3 Next · 80B-A3B Thinking | 80B | 4 | 26.211–48.506 | [Model card](https://huggingface.co/Qwen/Qwen3-Next-80B-A3B-Thinking) |
| gpt-oss · 120B | 120B | 1 | 63.387–63.387 | [Model card](https://huggingface.co/openai/gpt-oss-120b) |
| Command R+ 08-2024 · 104B | 104B | 3 | 36.039–45.852 | [Model card](https://huggingface.co/CohereForAI/c4ai-command-r-plus-08-2024) |
| Mistral Large 2407 · 123B | 123B | 3 | 41.620–47.009 | [Model card](https://huggingface.co/mistralai/Mistral-Large-Instruct-2407) |
| DeepSeek R1 Distill Llama · 70B | 70B | 4 | 24.369–49.950 | [Model card](https://huggingface.co/deepseek-ai/DeepSeek-R1-Distill-Llama-70B) |
| GLM 4.5 Air · 106B-A12B | 106B | 3 | 40.062–45.322 | [Model card](https://huggingface.co/zai-org/GLM-4.5-Air) |
| Qwen3.5 · 122B-A10B | 122B | 3 | 39.149–46.557 | [Model card](https://huggingface.co/Qwen/Qwen3.5-122B-A10B) |
| Nemotron 3.5 Bolt · 74B-A9B | 74B | 3 | 24.607–39.027 | [Model card](https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Bolt-74B-A9B-BF16) |
| Mixtral · 8×22B Instruct | 141B | 2 | 29.649–32.737 | [Model card](https://huggingface.co/mistralai/Mixtral-8x22B-Instruct-v0.1) |

## Runtime and quality limits

Parameter names are not memory budgets. MoE active parameters describe computation per token, while all expert weights still need storage and an appropriate memory/offload plan. Model weights are only part of the budget: KV cache, context, runtime buffers, projectors and operating-system headroom are additional. `tier` remains a file-size/hardware filter, not a model-quality ranking. All of these new variants are excluded from the existing 16 GB RAM / 6 GB VRAM recommendation profile.

- **gpt-oss 120B:** uses the [ggml-org single-file MXFP4 artifact](https://huggingface.co/ggml-org/gpt-oss-120b-GGUF), approximately 63.39 decimal GB. The original model is approximately 117B total/5.1B active parameters. MXFP4 is not an assertion that every tensor is uniformly four bits. Harmony parsing and actual device behavior still require validation. Small Eagle speculative draft files in that repository were deliberately excluded.
- **Qwen3 Next 80B:** instruct and thinking variants are separate families. The approximately 3B active count does not turn the weights into a 3B-size download. Thinking can increase elapsed time and context/cache use.
- **Qwen3.5 122B:** matching `mmproj-F16.gguf` metadata was verified. Its local name is `mmproj-Qwen3.5-122B-A10B-F16.gguf`, avoiding projector collisions with other Qwen families. Images require this additional projector and a supported engine/backend. Video capability is not claimed by the application.
- **NVIDIA Nemotron 3.5 Bolt 74B:** added as a text entry with explicit limitations. Its publisher also describes vision-language capabilities, but this entry does not advertise vision support, bundle a projector or include the small dflash draft model. It uses the separately named OpenMDW 1.1 license.
- **Mixtral 8×22B:** the available single-file IQ1_M and IQ1_S variants are extremely compressed. Both are tagged `extreme`, never recommended automatically even on a large machine, and explicitly warn about substantial quality loss. The 141B label is not a claim of better accuracy than smaller, less aggressively compressed models.

## License distinctions

License labels link to the original publisher rather than implying that all open-weight models use Apache 2.0. Llama 3.1/3.3 Community terms apply to the corresponding Meta models. DeepSeek R1 Distill Llama requires considering its MIT release together with underlying Llama terms. Mistral Large 2407 uses the Mistral Research license; Command R+ uses CC BY-NC 4.0. Qwen2.5 72B uses the [Qwen License Agreement](https://huggingface.co/Qwen/Qwen2.5-72B-Instruct/blob/main/LICENSE), not Apache 2.0 or a blanket research-only label. Newer Qwen Next/3.5 variants, Mixtral and gpt-oss use the license stated on their own cards. NVIDIA Bolt 3.5 uses OpenMDW 1.1 rather than inheriting a previous Nemotron family's license name. These labels identify source terms; consult the linked current text for intended use.

## Why not list the first shard of every giant model?

Kayriva's curated downloader currently downloads one verified GGUF target per catalog row. A first shard is not a complete model. The inspected current [Qwen3 235B](https://huggingface.co/unsloth/Qwen3-235B-A22B-GGUF), [Qwen3 235B Instruct 2507](https://huggingface.co/unsloth/Qwen3-235B-A22B-Instruct-2507-GGUF), [Qwen3.5 397B](https://huggingface.co/unsloth/Qwen3.5-397B-A17B-GGUF) and [Nemotron 3 Super 120B](https://huggingface.co/unsloth/NVIDIA-Nemotron-3-Super-120B-A12B-GGUF) repositories exposed only sharded weight variants for this check. They were not inserted as incomplete downloads. Historical web search results for a single-file 235B artifact did not override the current repository metadata.

A future multipart downloader must verify every shard, preserve exact part names, count total model bytes, resume/cancel the whole set coherently and avoid marking the model installed until all required parts pass verification. Manual local import already checks multipart completeness, but that does not make the curated single-file downloader multipart-capable.

## Added artifact IDs and immutable sources

The table is the exact change list. Detailed SHA-256, byte count, repository and commit values are stored in `models/catalog.json`.

| Catalog ID | Quantization | Weight GB | Immutable artifact |
| --- | --- | ---: | --- |
| `llama33-70b-ud-iq2_xxs` | UD-IQ2_XXS | 19.431 | [Verified file](https://huggingface.co/unsloth/Llama-3.3-70B-Instruct-GGUF/blob/8f14c5c5d06fca109ff16f94496147a8479711de/Llama-3.3-70B-Instruct-UD-IQ2_XXS.gguf) |
| `llama33-70b-q3_k_m` | Q3_K_M | 34.267 | [Verified file](https://huggingface.co/unsloth/Llama-3.3-70B-Instruct-GGUF/blob/8f14c5c5d06fca109ff16f94496147a8479711de/Llama-3.3-70B-Instruct-Q3_K_M.gguf) |
| `llama33-70b-iq4_xs` | IQ4_XS | 37.935 | [Verified file](https://huggingface.co/unsloth/Llama-3.3-70B-Instruct-GGUF/blob/8f14c5c5d06fca109ff16f94496147a8479711de/Llama-3.3-70B-Instruct-IQ4_XS.gguf) |
| `llama33-70b-q4_k_m` | Q4_K_M | 42.520 | [Verified file](https://huggingface.co/unsloth/Llama-3.3-70B-Instruct-GGUF/blob/8f14c5c5d06fca109ff16f94496147a8479711de/Llama-3.3-70B-Instruct-Q4_K_M.gguf) |
| `llama33-70b-q5_k_m` | Q5_K_M | 49.950 | [Verified file](https://huggingface.co/unsloth/Llama-3.3-70B-Instruct-GGUF/blob/8f14c5c5d06fca109ff16f94496147a8479711de/Llama-3.3-70B-Instruct-Q5_K_M.gguf) |
| `llama31-70b-iq2_m` | IQ2_M | 24.119 | [Verified file](https://huggingface.co/bartowski/Meta-Llama-3.1-70B-Instruct-GGUF/blob/83fb6e83d0a8aada42d499259bc929d922e9a558/Meta-Llama-3.1-70B-Instruct-IQ2_M.gguf) |
| `llama31-70b-q3_k_m` | Q3_K_M | 34.267 | [Verified file](https://huggingface.co/bartowski/Meta-Llama-3.1-70B-Instruct-GGUF/blob/83fb6e83d0a8aada42d499259bc929d922e9a558/Meta-Llama-3.1-70B-Instruct-Q3_K_M.gguf) |
| `llama31-70b-q4_k_m` | Q4_K_M | 42.520 | [Verified file](https://huggingface.co/bartowski/Meta-Llama-3.1-70B-Instruct-GGUF/blob/83fb6e83d0a8aada42d499259bc929d922e9a558/Meta-Llama-3.1-70B-Instruct-Q4_K_M.gguf) |
| `qwen25-72b-iq2_m` | IQ2_M | 29.339 | [Verified file](https://huggingface.co/bartowski/Qwen2.5-72B-Instruct-GGUF/blob/d43fd973131bce821f41e2df3c78c6fe15c5627a/Qwen2.5-72B-Instruct-IQ2_M.gguf) |
| `qwen25-72b-iq3_m` | IQ3_M | 35.504 | [Verified file](https://huggingface.co/bartowski/Qwen2.5-72B-Instruct-GGUF/blob/d43fd973131bce821f41e2df3c78c6fe15c5627a/Qwen2.5-72B-Instruct-IQ3_M.gguf) |
| `qwen25-72b-iq4_xs` | IQ4_XS | 39.709 | [Verified file](https://huggingface.co/bartowski/Qwen2.5-72B-Instruct-GGUF/blob/d43fd973131bce821f41e2df3c78c6fe15c5627a/Qwen2.5-72B-Instruct-IQ4_XS.gguf) |
| `qwen25-72b-q4_k_m` | Q4_K_M | 47.416 | [Verified file](https://huggingface.co/bartowski/Qwen2.5-72B-Instruct-GGUF/blob/d43fd973131bce821f41e2df3c78c6fe15c5627a/Qwen2.5-72B-Instruct-Q4_K_M.gguf) |
| `qwen3next80b-instruct-ud-iq2_xxs` | UD-IQ2_XXS | 26.211 | [Verified file](https://huggingface.co/unsloth/Qwen3-Next-80B-A3B-Instruct-GGUF/blob/6688872b7a4e5eb8a121ceea08009530a024ba1d/Qwen3-Next-80B-A3B-Instruct-UD-IQ2_XXS.gguf) |
| `qwen3next80b-instruct-ud-iq3_xxs` | UD-IQ3_XXS | 33.095 | [Verified file](https://huggingface.co/unsloth/Qwen3-Next-80B-A3B-Instruct-GGUF/blob/6688872b7a4e5eb8a121ceea08009530a024ba1d/Qwen3-Next-80B-A3B-Instruct-UD-IQ3_XXS.gguf) |
| `qwen3next80b-instruct-q3_k_m` | Q3_K_M | 38.300 | [Verified file](https://huggingface.co/unsloth/Qwen3-Next-80B-A3B-Instruct-GGUF/blob/6688872b7a4e5eb8a121ceea08009530a024ba1d/Qwen3-Next-80B-A3B-Instruct-Q3_K_M.gguf) |
| `qwen3next80b-instruct-q4_k_m` | Q4_K_M | 48.506 | [Verified file](https://huggingface.co/unsloth/Qwen3-Next-80B-A3B-Instruct-GGUF/blob/6688872b7a4e5eb8a121ceea08009530a024ba1d/Qwen3-Next-80B-A3B-Instruct-Q4_K_M.gguf) |
| `qwen3next80b-thinking-ud-iq2_xxs` | UD-IQ2_XXS | 26.211 | [Verified file](https://huggingface.co/unsloth/Qwen3-Next-80B-A3B-Thinking-GGUF/blob/6e6e89e27c5a838dba47ba7b14501183b3d76e10/Qwen3-Next-80B-A3B-Thinking-UD-IQ2_XXS.gguf) |
| `qwen3next80b-thinking-ud-iq3_xxs` | UD-IQ3_XXS | 32.960 | [Verified file](https://huggingface.co/unsloth/Qwen3-Next-80B-A3B-Thinking-GGUF/blob/6e6e89e27c5a838dba47ba7b14501183b3d76e10/Qwen3-Next-80B-A3B-Thinking-UD-IQ3_XXS.gguf) |
| `qwen3next80b-thinking-q3_k_m` | Q3_K_M | 38.300 | [Verified file](https://huggingface.co/unsloth/Qwen3-Next-80B-A3B-Thinking-GGUF/blob/6e6e89e27c5a838dba47ba7b14501183b3d76e10/Qwen3-Next-80B-A3B-Thinking-Q3_K_M.gguf) |
| `qwen3next80b-thinking-q4_k_m` | Q4_K_M | 48.506 | [Verified file](https://huggingface.co/unsloth/Qwen3-Next-80B-A3B-Thinking-GGUF/blob/6e6e89e27c5a838dba47ba7b14501183b3d76e10/Qwen3-Next-80B-A3B-Thinking-Q4_K_M.gguf) |
| `gptoss120b-mxfp4` | MXFP4 | 63.387 | [Verified file](https://huggingface.co/ggml-org/gpt-oss-120b-GGUF/blob/7200b74bea78b0a2964ef9f3897eefa401e890ff/gpt-oss-120b-MXFP4.gguf) |
| `commandrplus104b-iq2_m` | IQ2_M | 36.039 | [Verified file](https://huggingface.co/bartowski/c4ai-command-r-plus-08-2024-GGUF/blob/4cb2af9f9be9b2753915e67aa8d658cd031b8a21/c4ai-command-r-plus-08-2024-IQ2_M.gguf) |
| `commandrplus104b-iq3_xxs` | IQ3_XXS | 40.659 | [Verified file](https://huggingface.co/bartowski/c4ai-command-r-plus-08-2024-GGUF/blob/4cb2af9f9be9b2753915e67aa8d658cd031b8a21/c4ai-command-r-plus-08-2024-IQ3_XXS.gguf) |
| `commandrplus104b-q3_k_s` | Q3_K_S | 45.852 | [Verified file](https://huggingface.co/bartowski/c4ai-command-r-plus-08-2024-GGUF/blob/4cb2af9f9be9b2753915e67aa8d658cd031b8a21/c4ai-command-r-plus-08-2024-Q3_K_S.gguf) |
| `mistrallarge123b-iq2_m` | IQ2_M | 41.620 | [Verified file](https://huggingface.co/bartowski/Mistral-Large-Instruct-2407-GGUF/blob/948e70cf583002c3b3218d88be46fcb960b7d661/Mistral-Large-Instruct-2407-IQ2_M.gguf) |
| `mistrallarge123b-iq3_xxs` | IQ3_XXS | 47.009 | [Verified file](https://huggingface.co/bartowski/Mistral-Large-Instruct-2407-GGUF/blob/948e70cf583002c3b3218d88be46fcb960b7d661/Mistral-Large-Instruct-2407-IQ3_XXS.gguf) |
| `mistrallarge123b-q2_k` | Q2_K | 45.196 | [Verified file](https://huggingface.co/bartowski/Mistral-Large-Instruct-2407-GGUF/blob/948e70cf583002c3b3218d88be46fcb960b7d661/Mistral-Large-Instruct-2407-Q2_K.gguf) |
| `deepseekr1-llama70b-ud-iq2_m` | UD-IQ2_M | 24.369 | [Verified file](https://huggingface.co/unsloth/DeepSeek-R1-Distill-Llama-70B-GGUF/blob/732dd974083ea5877d7b6d788b36fe7c2e5eab36/DeepSeek-R1-Distill-Llama-70B-UD-IQ2_M.gguf) |
| `deepseekr1-llama70b-q3_k_m` | Q3_K_M | 34.267 | [Verified file](https://huggingface.co/unsloth/DeepSeek-R1-Distill-Llama-70B-GGUF/blob/732dd974083ea5877d7b6d788b36fe7c2e5eab36/DeepSeek-R1-Distill-Llama-70B-Q3_K_M.gguf) |
| `deepseekr1-llama70b-q4_k_m` | Q4_K_M | 42.520 | [Verified file](https://huggingface.co/unsloth/DeepSeek-R1-Distill-Llama-70B-GGUF/blob/732dd974083ea5877d7b6d788b36fe7c2e5eab36/DeepSeek-R1-Distill-Llama-70B-Q4_K_M.gguf) |
| `deepseekr1-llama70b-q5_k_m` | Q5_K_M | 49.950 | [Verified file](https://huggingface.co/unsloth/DeepSeek-R1-Distill-Llama-70B-GGUF/blob/732dd974083ea5877d7b6d788b36fe7c2e5eab36/DeepSeek-R1-Distill-Llama-70B-Q5_K_M.gguf) |
| `glm45air106b-ud-iq1_m` | UD-IQ1_M | 40.062 | [Verified file](https://huggingface.co/unsloth/GLM-4.5-Air-GGUF/blob/506d64aa8c5cfe9dbbf00bc7a15739438f83204d/GLM-4.5-Air-UD-IQ1_M.gguf) |
| `glm45air106b-ud-iq2_m` | UD-IQ2_M | 44.389 | [Verified file](https://huggingface.co/unsloth/GLM-4.5-Air-GGUF/blob/506d64aa8c5cfe9dbbf00bc7a15739438f83204d/GLM-4.5-Air-UD-IQ2_M.gguf) |
| `glm45air106b-q2_k` | Q2_K | 45.322 | [Verified file](https://huggingface.co/unsloth/GLM-4.5-Air-GGUF/blob/506d64aa8c5cfe9dbbf00bc7a15739438f83204d/GLM-4.5-Air-Q2_K.gguf) |
| `qwen35-122b-ud-iq2_m` | UD-IQ2_M | 39.149 | [Verified file](https://huggingface.co/unsloth/Qwen3.5-122B-A10B-GGUF/blob/51eab4d59d53f573fb9206cb3ce613f1d0aa392b/Qwen3.5-122B-A10B-UD-IQ2_M.gguf) |
| `qwen35-122b-ud-iq3_xxs` | UD-IQ3_XXS | 44.745 | [Verified file](https://huggingface.co/unsloth/Qwen3.5-122B-A10B-GGUF/blob/51eab4d59d53f573fb9206cb3ce613f1d0aa392b/Qwen3.5-122B-A10B-UD-IQ3_XXS.gguf) |
| `qwen35-122b-ud-iq3_s` | UD-IQ3_S | 46.557 | [Verified file](https://huggingface.co/unsloth/Qwen3.5-122B-A10B-GGUF/blob/51eab4d59d53f573fb9206cb3ce613f1d0aa392b/Qwen3.5-122B-A10B-UD-IQ3_S.gguf) |
| `nvidia-bolt35-74b-ud-iq2_m` | UD-IQ2_M | 24.607 | [Verified file](https://huggingface.co/unsloth/NVIDIA-Nemotron-3.5-Bolt-74B-A9B-GGUF/blob/34841e360524d421c564cc3ed247aa04a865473b/NVIDIA-Nemotron-3.5-Bolt-74B-A9B-UD-IQ2_M.gguf) |
| `nvidia-bolt35-74b-ud-iq3_xxs` | UD-IQ3_XXS | 31.561 | [Verified file](https://huggingface.co/unsloth/NVIDIA-Nemotron-3.5-Bolt-74B-A9B-GGUF/blob/34841e360524d421c564cc3ed247aa04a865473b/NVIDIA-Nemotron-3.5-Bolt-74B-A9B-UD-IQ3_XXS.gguf) |
| `nvidia-bolt35-74b-ud-q3_k_xl` | UD-Q3_K_XL | 39.027 | [Verified file](https://huggingface.co/unsloth/NVIDIA-Nemotron-3.5-Bolt-74B-A9B-GGUF/blob/34841e360524d421c564cc3ed247aa04a865473b/NVIDIA-Nemotron-3.5-Bolt-74B-A9B-UD-Q3_K_XL.gguf) |
| `mixtral8x22b-iq1_m` | IQ1_M | 32.737 | [Verified file](https://huggingface.co/MaziyarPanahi/Mixtral-8x22B-Instruct-v0.1-GGUF/blob/9f2f6c5ec37f9bce5f5f3a7ff07b11d573443e62/Mixtral-8x22B-Instruct-v0.1.IQ1_M.gguf) |
| `mixtral8x22b-iq1_s` | IQ1_S | 29.649 | [Verified file](https://huggingface.co/MaziyarPanahi/Mixtral-8x22B-Instruct-v0.1-GGUF/blob/9f2f6c5ec37f9bce5f5f3a7ff07b11d573443e62/Mixtral-8x22B-Instruct-v0.1.IQ1_S.gguf) |

## Validation

Catalog tests verify case-insensitive filename uniqueness, unique download identities, complete single-file targets, SHA/commit format, exact decimal byte conversion, conservative low-memory recommendations, extreme-quantization exclusion, projector identity, auxiliary/draft-file exclusion and explicit special licenses. These are runnable offline checks:

```bash
PYTHONPATH=src python3 -m unittest src.tests.test_model_library src.tests.test_catalog_sync -v
```

The targeted suite passed **14 tests** after the expansion. Network checks used small metadata/model-card responses only. User models, chats, settings and installed engines were left unchanged.

## Expansion — 21 December 2026 (194 variants)

With backward-compatible multipart/sharded GGUF download support implemented in `download.py`, `catalog_sync.py` and `model_library.py`, **11 additional Hugging Face API-verified entries** (9 single-file + 2 three-shard flagships) were appended while preserving all 183 prior entries verbatim:

- **Single-file strong variants:** `devstral-small2-24b-q4_k_m`, `devstral-small2-24b-q5_k_m`, `devstral-small2-24b-q8_0`, `qwen3-coder-next-80b-ud-iq2_xxs`, `qwen3-coder-next-80b-q4_k_m`, `gemma3-27b-q4_k_m`, `gemma3-27b-q5_k_m`, `qwen3-coder30b-a3b-q5_k_m`, `qwen3-coder30b-a3b-q8_0`.
- **Multipart (3-shard) flagships:** `qwen3-235b-a22b-2507-q4_k_m` (`unsloth/Qwen3-235B-A22B-Instruct-2507-GGUF`) and `nvidia-nemotron3-super-120b-ud-iq2_xxs` (`unsloth/NVIDIA-Nemotron-3-Super-120B-A12B-GGUF`). Every shard carries an immutable commit, exact byte count and LFS SHA-256 checksum.

*(Previous note: "Why not list the first shard of every giant model?" → [Updated → Multipart GGUF downloader implemented] The downloader, catalog sync and installed filter now track and verify all shards before marking a model installed.)*

## Changelog

- **2026-12-21 — 194-entry expansion & multipart support:** Appended 11 live HF-verified models (including 2 three-shard flagships) and documented the multipart downloader update. All prior 183 entries and notes were preserved.
- **2026-12-21 — Wave 2 expansion (226 variants):** Appended 32 additional live HF-verified models (Qwen3 30B-A3B 2507 Instruct/Thinking, Qwen3 4B 2507 Instruct/Thinking, Qwen3 235B-A22B Thinking 2507 3-shard, Mistral Small 3.2 24B, Magistral Small 2506 24B, Gemma 3n E4B, Phi-4 Reasoning Plus 14B, Llama 4 Scout 17B-16E 109B single/2-shard, DeepSeek R1 Distill Qwen 32B, and Q5/Q8 additions for DeepSeek R1 0528 8B and GLM 4.7 Flash). All 194 prior entries preserved verbatim.
- **2026-12-21 — Wave 6 uncensored 70B–80B expansion (270 variants):** Appended 44 live HF-verified uncensored/abliterated GGUF entries across 1-bit through 8-bit (`Llama 3.3 70B Uncensored`, `DeepSeek R1 Distill Llama 70B Uncensored`, `Qwen2.5 72B Uncensored`, `Qwen3 Next 80B-A3B Instruct Uncensored`, `Qwen3 Next 80B-A3B Thinking Uncensored`, including 2-shard Q5/Q6/Q8 variants). All 226 prior entries preserved verbatim.
