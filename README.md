# AI Class Inventor (Rust)

Rust implementation of AI-style automatic class invention from JSON-like sample data.
The project analyzes input records, infers field structure, and creates runtime class
definitions with validation and pattern-aware helper behavior.

## Features

### 1) Basic Class Invention (`ClassInventor`)
- Infers field types from `serde_json::Value`
- Detects required/common fields across samples
- Builds an `InventedClass` that can create validated instances

### 2) Pattern-Based Invention (`PatternBasedInventor`)
- Detects common structural patterns:
  - Coordinates (`x`, `y`) -> distance + move helpers
  - Price fields (`price`, `cost`, `amount`) -> discount helper
  - Time-like fields (`timestamp`, `time`, `date`) -> recency helper
- Adds feature flags to generated classes

### 3) Automatic Hierarchies (`InheritanceInventor`)
- Builds a shared base shape from grouped datasets
- Produces specialized class descriptors per group
- Separates common and unique attributes

### 4) ML-Style Pattern Learning (`MLStyleClassInventor`)
- Trains on example class datasets
- Uses Jaccard similarity to match new samples to learned patterns
- Suggests class names from best learned match
- Warns for numeric outliers outside learned ranges

## Project Structure

There are two Rust crates in this repository:

- `rust_class_inventor/` - Main demo + full implementation
- `./` (root crate) - Minimal placeholder crate

Main implementation files:

- `rust_class_inventor/src/class_inventor.rs`
- `rust_class_inventor/src/ml_class_inventor.rs`
- `rust_class_inventor/src/main.rs`

## Quick Start

### Requirements
- Rust toolchain installed (`cargo`, `rustc`)

### Run the full demo crate

```bash
cd rust_class_inventor
cargo run
```

This runs:
- Basic class invention demo
- Pattern-based demo (coordinates + pricing)
- Hierarchy generation demo
- ML-style training/invention demo

### Build only

```bash
cd rust_class_inventor
cargo build
```

## Example API Usage (Rust)

```rust
use serde_json::{Map, Value};
use rust_class_inventor::class_inventor::ClassInventor;

let mut inventor = ClassInventor::new();
let samples: Vec<Map<String, Value>> = vec![
    serde_json::from_value(serde_json::json!({"name":"Alice","age":30})).unwrap(),
    serde_json::from_value(serde_json::json!({"name":"Bob","age":25})).unwrap(),
];

let cls = inventor.analyze_and_invent(&samples, "User");
let instance = cls.create_instance(
    serde_json::from_value(serde_json::json!({"name":"Charlie","age":28})).unwrap()
).unwrap();

println!("{}", instance.repr());
println!("{:?}", instance.validate());
```

## How It Works

### Type Inference
- `infer_types()` scans all samples and collects observed `FieldType` values
- If multiple types are seen for one field, that field becomes `FieldType::Any`

### Pattern Detection
- `detect_pattern()` checks field presence for predefined feature signatures
- Features are stored on `InventedClass` and used by instance helpers

### Instance Helpers
- `distance_from_origin()` for coordinate-like records
- `move_by(dx, dy)` for coordinate updates
- `apply_discount(pct)` for price-like records
- `is_recent(days)` placeholder for time-like records

### ML-Style Matching
- `train()` extracts:
  - field-name sets
  - naming conventions (`snake_case`, `camelCase`)
  - numeric value ranges
- `invent_class()` chooses best learned pattern using Jaccard score

## Current Limitations

- Rule-based pattern detection (not learned behavior generation)
- Type inference is shallow (`serde_json::Value` categories)
- No persistence of learned patterns between runs
- Time-recency behavior is a placeholder

## Future Improvements

- Rich nested schema inference
- Persist/restore learned patterns
- Better timestamp parsing + true recency checks
- Configurable feature detectors
- Optional code generation (`struct` output) from discovered schemas

## License

Free to use and modify for any purpose.
