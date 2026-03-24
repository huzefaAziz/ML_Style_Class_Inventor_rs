use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FieldType {
    Null,
    Bool,
    Number,
    String,
    Array,
    Object,
    Any,
}

impl FieldType {
    fn from_value(v: &Value) -> Self {
        match v {
            Value::Null => FieldType::Null,
            Value::Bool(_) => FieldType::Bool,
            Value::Number(_) => FieldType::Number,
            Value::String(_) => FieldType::String,
            Value::Array(_) => FieldType::Array,
            Value::Object(_) => FieldType::Object,
        }
    }
}

#[derive(Debug, Clone)]
pub struct InventedClass {
    pub name: String,
    pub field_types: HashMap<String, FieldType>,
    pub common_fields: HashSet<String>,
    pub features: HashSet<String>,
}

impl InventedClass {
    pub fn create_instance(&self, kwargs: Map<String, Value>) -> Result<InventedInstance, String> {
        for required in &self.common_fields {
            if !kwargs.contains_key(required) {
                return Err(format!("Required field '{}' missing", required));
            }
        }

        let mut data = Map::new();
        for (k, v) in kwargs {
            data.insert(k, v);
        }

        Ok(InventedInstance {
            class_name: self.name.clone(),
            field_types: self.field_types.clone(),
            features: self.features.clone(),
            data,
        })
    }
}

#[derive(Debug, Clone)]
pub struct InventedInstance {
    pub class_name: String,
    pub field_types: HashMap<String, FieldType>,
    pub features: HashSet<String>,
    pub data: Map<String, Value>,
}

impl InventedInstance {
    pub fn validate(&self) -> (bool, String) {
        for (field, expected) in &self.field_types {
            if *expected == FieldType::Any {
                continue;
            }
            if let Some(actual) = self.data.get(field) {
                let actual_type = FieldType::from_value(actual);
                if &actual_type != expected {
                    return (
                        false,
                        format!("Field '{}' should be {:?}, got {:?}", field, expected, actual_type),
                    );
                }
            }
        }
        (true, "Valid".to_string())
    }

    pub fn to_dict(&self) -> Map<String, Value> {
        self.data.clone()
    }

    pub fn repr(&self) -> String {
        let mut keys: Vec<&String> = self.data.keys().collect();
        keys.sort();
        let attrs = keys
            .into_iter()
            .map(|k| format!("{}={}", k, self.data.get(k).unwrap()))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{}({})", self.class_name, attrs)
    }

    pub fn distance_from_origin(&self) -> Option<f64> {
        if !self.features.contains("has_coordinates") {
            return None;
        }
        let x = self.data.get("x")?.as_f64()?;
        let y = self.data.get("y")?.as_f64()?;
        Some((x * x + y * y).sqrt())
    }

    pub fn move_by(&mut self, dx: f64, dy: f64) -> bool {
        if !self.features.contains("has_coordinates") {
            return false;
        }
        let x = self.data.get("x").and_then(|v| v.as_f64());
        let y = self.data.get("y").and_then(|v| v.as_f64());
        match (x, y) {
            (Some(xv), Some(yv)) => {
                self.data.insert("x".to_string(), Value::from(xv + dx));
                self.data.insert("y".to_string(), Value::from(yv + dy));
                true
            }
            _ => false,
        }
    }

    pub fn is_recent(&self, _days: u32) -> Option<bool> {
        if self.features.contains("has_timestamp") {
            Some(true)
        } else {
            None
        }
    }

    pub fn apply_discount(&mut self, percentage: f64) -> bool {
        if !self.features.contains("has_price") {
            return false;
        }
        let fields = ["price", "cost", "amount"];
        for field in fields {
            if let Some(v) = self.data.get(field).and_then(|x| x.as_f64()) {
                self.data
                    .insert(field.to_string(), Value::from(v * (1.0 - percentage / 100.0)));
                return true;
            }
        }
        false
    }
}

pub struct ClassInventor {
    pub invented_classes: HashMap<String, InventedClass>,
}

impl ClassInventor {
    pub fn new() -> Self {
        Self {
            invented_classes: HashMap::new(),
        }
    }

    pub fn analyze_and_invent(
        &mut self,
        data_samples: &[Map<String, Value>],
        base_name: &str,
    ) -> InventedClass {
        let field_types = infer_types(data_samples);
        let common_fields = find_common_fields(data_samples);
        let class_name = format!("{}_{}", base_name, self.invented_classes.len());
        let cls = InventedClass {
            name: class_name.clone(),
            field_types,
            common_fields,
            features: HashSet::new(),
        };
        self.invented_classes.insert(class_name, cls.clone());
        cls
    }
}

pub struct PatternBasedInventor {
    pub base: ClassInventor,
}

impl PatternBasedInventor {
    pub fn new() -> Self {
        Self {
            base: ClassInventor::new(),
        }
    }

    pub fn analyze_and_invent(
        &mut self,
        data_samples: &[Map<String, Value>],
        base_name: &str,
    ) -> InventedClass {
        let mut cls = self.base.analyze_and_invent(data_samples, base_name);
        if detect_pattern("has_coordinates", &cls.field_types) {
            cls.features.insert("has_coordinates".to_string());
        }
        if detect_pattern("has_timestamp", &cls.field_types) {
            cls.features.insert("has_timestamp".to_string());
        }
        if detect_pattern("has_price", &cls.field_types) {
            cls.features.insert("has_price".to_string());
        }
        self.base
            .invented_classes
            .insert(cls.name.clone(), cls.clone());
        cls
    }
}

pub struct InheritanceClass {
    pub name: String,
    pub common_attrs: HashSet<String>,
    pub unique_attrs: HashSet<String>,
}

pub struct InheritanceInventor;

impl InheritanceInventor {
    pub fn create_hierarchy(
        grouped_samples: &HashMap<String, Vec<Map<String, Value>>>,
    ) -> HashMap<String, InheritanceClass> {
        let mut all_samples = Vec::new();
        for samples in grouped_samples.values() {
            for sample in samples {
                all_samples.push(sample.clone());
            }
        }

        let common_attrs = find_common_fields(&all_samples);
        let mut classes = HashMap::new();
        classes.insert(
            "Base".to_string(),
            InheritanceClass {
                name: "AutoBase".to_string(),
                common_attrs: common_attrs.clone(),
                unique_attrs: HashSet::new(),
            },
        );

        for (group, samples) in grouped_samples {
            let mut all_attrs = HashSet::new();
            for sample in samples {
                for k in sample.keys() {
                    all_attrs.insert(k.clone());
                }
            }
            let unique_attrs = all_attrs
                .difference(&common_attrs)
                .cloned()
                .collect::<HashSet<_>>();

            classes.insert(
                group.clone(),
                InheritanceClass {
                    name: format!("Auto{}", group),
                    common_attrs: common_attrs.clone(),
                    unique_attrs,
                },
            );
        }

        classes
    }
}

pub fn infer_types(samples: &[Map<String, Value>]) -> HashMap<String, FieldType> {
    let mut type_map: HashMap<String, HashSet<FieldType>> = HashMap::new();
    for sample in samples {
        for (k, v) in sample {
            type_map
                .entry(k.clone())
                .or_default()
                .insert(FieldType::from_value(v));
        }
    }

    let mut out = HashMap::new();
    for (k, ts) in type_map {
        if ts.len() == 1 {
            out.insert(k, ts.into_iter().next().unwrap());
        } else {
            out.insert(k, FieldType::Any);
        }
    }
    out
}

pub fn find_common_fields(samples: &[Map<String, Value>]) -> HashSet<String> {
    if samples.is_empty() {
        return HashSet::new();
    }
    let mut common: HashSet<String> = samples[0].keys().cloned().collect();
    for sample in &samples[1..] {
        let keys: HashSet<String> = sample.keys().cloned().collect();
        common = common.intersection(&keys).cloned().collect();
    }
    common
}

pub fn detect_pattern(pattern: &str, fields: &HashMap<String, FieldType>) -> bool {
    match pattern {
        "has_coordinates" => fields.contains_key("x") && fields.contains_key("y"),
        "has_timestamp" => {
            fields.contains_key("timestamp")
                || fields.contains_key("time")
                || fields.contains_key("date")
        }
        "has_price" => {
            fields.contains_key("price")
                || fields.contains_key("cost")
                || fields.contains_key("amount")
        }
        _ => false,
    }
}
