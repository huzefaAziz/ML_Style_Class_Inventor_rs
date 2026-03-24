# Rust Class Inventor

Rust conversion of the Python files:

- `class_inventor.py`
- `ml_class_inventor.py`

This project demonstrates dynamic, data-driven "class invention" behavior using `serde_json::Value` and map-based instances.

## Features

- Basic class invention from sample data (`ClassInventor`)
- Pattern-based enhancements (`PatternBasedInventor`)
  - coordinate helpers (`distance_from_origin`, `move_by`)
  - financial helper (`apply_discount`)
  - timestamp flag support (`is_recent` placeholder)
- Automatic hierarchy metadata generation (`InheritanceInventor`)
- ML-style pattern learning and matching (`MLStyleClassInventor`)
  - learns field patterns from training sets
  - performs Jaccard-like field similarity matching
  - warns when numeric inputs are outside learned value ranges

## Project Structure

- `src/class_inventor.rs` - Core inventor logic and pattern-based behavior
- `src/ml_class_inventor.rs` - ML-style learning/matching logic
- `src/main.rs` - End-to-end demo runner

## Requirements

- Rust toolchain (stable), with `cargo`

## Build and Run

From this directory:

```bash
cargo check
cargo run
```

## Notes

- The Rust version models dynamic Python attributes as `serde_json::Map<String, Value>`.
- Some methods/fields are intentionally present for parity with the Python design and may show `dead_code` warnings unless used in `main.rs`.
