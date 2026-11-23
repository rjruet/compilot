# Assistant evaluation corpus

This is the **seed scaffold** for the assistant workstream (A1). It is not the
final 800-sentence corpus and it is not training data.

## Splits

| Split | Use |
|---|---|
| `adapt` | Prompt/style examples for later tuning; never used as the held-out score |
| `dev` | Development checks and feature tuning |
| `heldout` | Final comparison only; frozen after review |

## Categories

- `english`
- `bengali`
- `mixed`
- `banglish`
- `reply`
- `phonetic`

## Record schema

One JSON object per line:

```json
{
  "id": "banglish-dev-001",
  "category": "banglish",
  "split": "dev",
  "context": "ajker meeting",
  "target": "kokhon?",
  "full": "ajker meeting kokhon?",
  "tags": ["casual_chat", "short_question"],
  "variants": ["kkhon", "kokhn"],
  "source": "original"
}
```

Rules enforced by `bench/tests/assistant_corpus.rs`:

- unique `id`
- non-empty `context`, `target`, `full`
- `full` contains `target`
- `category` is one of the six values above
- `split` is `adapt`, `dev`, or `heldout`
- `source` is `original` or `licensed`
- Banglish and phonetic rows carry at least one variant or note

## Review gate

Before this corpus can be called a benchmark:

1. Expand to the planned category counts.
2. Have a human review at least 10% of Bengali and Banglish rows.
3. Freeze the `heldout` split.
4. Record the review date and reviewer in the corpus manifest.

The current seed is synthetic and hand-authored. It does not establish product
quality.
