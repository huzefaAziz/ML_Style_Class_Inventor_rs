use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};

use crate::class_inventor::{infer_types, FieldType, InventedClass, InventedInstance};

#[derive(Debug, Clone)]
pub struct LearnedPattern {
    pub class_name: String,
    pub field_names: HashSet<String>,
    pub naming_conventions: HashMap<String, usize>,
    pub value_ranges: HashMap<String, (f64, f64)>,
}

pub struct MLStyleClassInventor {
    pub invented_classes: HashMap<String, InventedClass>,
    pub learned_patterns: Vec<LearnedPattern>,
}

impl MLStyleClassInventor {
    pub fn new() -> Self {
        Self {
            invented_classes: HashMap::new(),
            learned_patterns: Vec::new(),
        }
    }

    pub fn train(&mut self, training_data: &[TrainingItem]) {
        for item in training_data {
            let patterns = extract_patterns(&item.samples);
            self.learned_patterns.push(LearnedPattern {
                class_name: item.class_name.clone(),
                field_names: patterns.field_names,
                naming_conventions: patterns.naming_conventions,
                value_ranges: patterns.value_ranges,
            });
        }
        println!("Learned {} class patterns", self.learned_patterns.len());
    }

    pub fn invent_class(&mut self, samples: &[Map<String, Value>], hint: Option<&str>) -> InventedClass {
        let best_match = self.find_best_pattern_match(samples);
        let class_name = match (hint, &best_match) {
            (Some(h), _) => format!("Auto{}", h),
            (None, Some(p)) => format!("Auto{}", p.class_name),
            (None, None) => format!("AutoDiscovered_{}", self.invented_classes.len()),
        };
        let new_class = self.build_class(&class_name, samples, best_match.as_ref());
        self.invented_classes
            .insert(new_class.name.clone(), new_class.clone());
        new_class
    }

    pub fn create_instance_with_validation(
        &self,
        class_def: &InventedClass,
        kwargs: Map<String, Value>,
        samples: &[Map<String, Value>],
    ) -> Result<InventedInstance, String> {
        let value_ranges = detect_value_ranges(samples);
        for (field, value) in &kwargs {
            if let Some((min_v, max_v)) = value_ranges.get(field) {
                if let Some(n) = value.as_f64() {
                    if n < min_v * 0.8 || n > max_v * 1.2 {
                        println!(
                            "Warning: {}={} is outside typical range [{}, {}]",
                            field, n, min_v, max_v
                        );
                    }
                }
            }
        }
        class_def.create_instance(kwargs)
    }

    fn find_best_pattern_match(&self, samples: &[Map<String, Value>]) -> Option<LearnedPattern> {
        let mut sample_fields = HashSet::new();
        for sample in samples {
            for k in sample.keys() {
                sample_fields.insert(k.clone());
            }
        }

        let mut best_score = 0.0_f64;
        let mut best_pattern = None;
        for learned in &self.learned_patterns {
            let intersection = sample_fields.intersection(&learned.field_names).count() as f64;
            let union = sample_fields.union(&learned.field_names).count() as f64;
            if union > 0.0 {
                let score = intersection / union;
                if score > best_score {
                    best_score = score;
                    best_pattern = Some(learned.clone());
                }
            }
        }
        if best_score > 0.5 {
            best_pattern
        } else {
            None
        }
    }

    fn build_class(
        &self,
        name: &str,
        samples: &[Map<String, Value>],
        pattern_match: Option<&LearnedPattern>,
    ) -> InventedClass {
        let field_types = infer_types(samples);
        let mut common_fields = HashSet::new();
        if let Some(first) = samples.first() {
            common_fields = first.keys().cloned().collect();
            for sample in &samples[1..] {
                let keys: HashSet<String> = sample.keys().cloned().collect();
                common_fields = common_fields.intersection(&keys).cloned().collect();
            }
        }

        let mut cls = InventedClass {
            name: name.to_string(),
            field_types,
            common_fields,
            features: HashSet::new(),
        };

        if let Some(m) = pattern_match {
            cls.features.insert(format!("learned_from:{}", m.class_name));
        }
        cls
    }
}

pub struct TrainingItem {
    pub class_name: String,
    pub samples: Vec<Map<String, Value>>,
}

pub struct ExtractedPatterns {
    pub field_names: HashSet<String>,
    pub naming_conventions: HashMap<String, usize>,
    pub value_ranges: HashMap<String, (f64, f64)>,
}

pub fn extract_patterns(samples: &[Map<String, Value>]) -> ExtractedPatterns {
    ExtractedPatterns {
        field_names: get_field_patterns(samples),
        naming_conventions: detect_naming_conventions(samples),
        value_ranges: detect_value_ranges(samples),
    }
}

pub fn get_field_patterns(samples: &[Map<String, Value>]) -> HashSet<String> {
    let mut fields = HashSet::new();
    for sample in samples {
        for key in sample.keys() {
            fields.insert(key.clone());
        }
    }
    fields
}

pub fn detect_naming_conventions(samples: &[Map<String, Value>]) -> HashMap<String, usize> {
    let mut conventions = HashMap::<String, usize>::new();
    for sample in samples {
        for key in sample.keys() {
            if key.contains('_') {
                *conventions.entry("snake_case".to_string()).or_insert(0) += 1;
            } else if key
                .chars()
                .skip(1)
                .any(|c| c.is_ascii_uppercase())
            {
                *conventions.entry("camelCase".to_string()).or_insert(0) += 1;
            }
        }
    }
    conventions
}

pub fn detect_value_ranges(samples: &[Map<String, Value>]) -> HashMap<String, (f64, f64)> {
    let mut ranges = HashMap::<String, (f64, f64)>::new();
    for sample in samples {
        for (key, value) in sample {
            let numeric = match value {
                Value::Number(n) => n.as_f64(),
                _ => None,
            };
            if let Some(v) = numeric {
                ranges
                    .entry(key.clone())
                    .and_modify(|(min_v, max_v)| {
                        *min_v = min_v.min(v);
                        *max_v = max_v.max(v);
                    })
                    .or_insert((v, v));
            }
        }
    }
    ranges
}

pub fn to_json_compatible(data: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    for (k, v) in data {
        match v {
            Value::String(_) | Value::Number(_) | Value::Bool(_) | Value::Null => {
                out.insert(k.clone(), v.clone());
            }
            _ => {
                out.insert(k.clone(), Value::String(v.to_string()));
            }
        }
    }
    out
}

#[allow(dead_code)]
fn _keep_field_type_used(_: FieldType) {}
