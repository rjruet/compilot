# Corpus licensing notes

**Status:** the checked-in corpora are hand-authored/synthetic seeds, not
licensed production data.

- `en_next.jsonl`, `en_heldout_next.jsonl`, `bn_next.jsonl`,
  `bn_heldout_next.jsonl`, `mixed_next.jsonl`, `typos.jsonl`, and
  `grammar.jsonl` were written for this repository.
- `domains/*.jsonl` are 20 synthetic domain slices (60 cases) written for the
  Phase 0 coverage dashboard.
- `lid.jsonl` is a hand-authored language-ID slice. Labels follow
  `core/src/language.rs`; it is not an independent linguistic corpus.

Phase 0's "licensed/consented corpora" item remains **blocked on data rights**:
we do not have a licence for a production email/chat/docs corpus or a
human-labelled Bengali GEC set. Do not represent these synthetic files as
licensed data, and do not tune on the held-out split.

To close the licensing gate, add each corpus with:
1. a written licence or consent record,
2. its source and collection date,
3. a frozen hash,
4. a held-out split that is excluded from training and tuning.
