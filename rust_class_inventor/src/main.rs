mod class_inventor;
mod ml_class_inventor;

use std::collections::HashMap;

use class_inventor::{ClassInventor, InheritanceInventor, PatternBasedInventor};
use ml_class_inventor::{to_json_compatible, MLStyleClassInventor, TrainingItem};
use serde_json::{Map, Value};

fn obj(pairs: &[(&str, Value)]) -> Map<String, Value> {
    let mut m = Map::new();
    for (k, v) in pairs {
        m.insert((*k).to_string(), v.clone());
    }
    m
}

fn demo_basic_and_pattern() -> Result<(), String> {
    println!("{}", "=".repeat(60));
    println!("AI Class Inventor Demo (Rust)");
    println!("{}", "=".repeat(60));

    println!("\n1. Basic Class Invention:");
    println!("{}", "-".repeat(60));

    let mut inventor = ClassInventor::new();
    let user_samples = vec![
        obj(&[
            ("name", Value::from("Alice")),
            ("age", Value::from(30)),
            ("email", Value::from("alice@example.com")),
        ]),
        obj(&[
            ("name", Value::from("Bob")),
            ("age", Value::from(25)),
            ("email", Value::from("bob@example.com")),
        ]),
        obj(&[
            ("name", Value::from("Charlie")),
            ("age", Value::from(35)),
            ("email", Value::from("charlie@example.com")),
        ]),
    ];
    let user_class = inventor.analyze_and_invent(&user_samples, "User");
    println!("Created class: {}", user_class.name);
    println!("Common fields: {:?}", user_class.common_fields);
    println!("Field types: {:?}", user_class.field_types);

    let user1 = user_class.create_instance(obj(&[
        ("name", Value::from("David")),
        ("age", Value::from(28)),
        ("email", Value::from("david@example.com")),
    ]))?;
    println!("\nInstance: {}", user1.repr());
    println!("Validation: {:?}", user1.validate());
    println!("As map: {:?}", user1.to_dict());

    println!("\n\n2. Pattern-Based Class Invention:");
    println!("{}", "-".repeat(60));

    let mut smart = PatternBasedInventor::new();
    let location_samples = vec![
        obj(&[("x", Value::from(10.0)), ("y", Value::from(20.0)), ("name", Value::from("Point A"))]),
        obj(&[("x", Value::from(30.0)), ("y", Value::from(40.0)), ("name", Value::from("Point B"))]),
        obj(&[("x", Value::from(50.0)), ("y", Value::from(60.0)), ("name", Value::from("Point C"))]),
    ];
    let location_class = smart.analyze_and_invent(&location_samples, "Location");
    println!("Created class: {}", location_class.name);
    let mut point = location_class.create_instance(obj(&[
        ("x", Value::from(3.0)),
        ("y", Value::from(4.0)),
        ("name", Value::from("Origin Point")),
    ]))?;
    println!("\nInstance: {}", point.repr());
    println!("Distance from origin: {:?}", point.distance_from_origin());
    point.move_by(1.0, 1.0);
    println!("After moving: {}", point.repr());
    println!("Recent check placeholder: {:?}", point.is_recent(7));

    let product_samples = vec![
        obj(&[
            ("name", Value::from("Widget")),
            ("price", Value::from(19.99)),
            ("category", Value::from("Tools")),
        ]),
        obj(&[
            ("name", Value::from("Gadget")),
            ("price", Value::from(29.99)),
            ("category", Value::from("Electronics")),
        ]),
    ];
    let product_class = smart.analyze_and_invent(&product_samples, "Product");
    println!("\nCreated class: {}", product_class.name);
    let mut product = product_class.create_instance(obj(&[
        ("name", Value::from("SuperWidget")),
        ("price", Value::from(100.0)),
        ("category", Value::from("Premium")),
    ]))?;
    println!("Instance: {}", product.repr());
    product.apply_discount(20.0);
    println!("After 20% discount: {}", product.repr());

    println!("\n\n3. Automatic Class Hierarchy:");
    println!("{}", "-".repeat(60));
    let mut grouped_data: HashMap<String, Vec<Map<String, Value>>> = HashMap::new();
    grouped_data.insert(
        "Employee".to_string(),
        vec![
            obj(&[
                ("name", Value::from("Alice")),
                ("id", Value::from(1)),
                ("salary", Value::from(50000)),
                ("department", Value::from("Engineering")),
            ]),
            obj(&[
                ("name", Value::from("Bob")),
                ("id", Value::from(2)),
                ("salary", Value::from(60000)),
                ("department", Value::from("Sales")),
            ]),
        ],
    );
    grouped_data.insert(
        "Customer".to_string(),
        vec![
            obj(&[
                ("name", Value::from("Charlie")),
                ("id", Value::from(3)),
                ("loyalty_points", Value::from(100)),
            ]),
            obj(&[
                ("name", Value::from("David")),
                ("id", Value::from(4)),
                ("loyalty_points", Value::from(200)),
            ]),
        ],
    );
    let classes = InheritanceInventor::create_hierarchy(&grouped_data);
    println!("Created class hierarchy:");
    for (k, v) in &classes {
        println!("  - {} ({})", k, v.name);
        println!("    common attrs: {:?}", v.common_attrs);
        println!("    unique attrs: {:?}", v.unique_attrs);
    }
    Ok(())
}

fn demo_ml_style() -> Result<(), String> {
    println!("\n{}", "=".repeat(70));
    println!("ML-Style Class Inventor Demo (Rust)");
    println!("{}", "=".repeat(70));

    let mut inventor = MLStyleClassInventor::new();
    let training_data = vec![
        TrainingItem {
            class_name: "Vehicle".to_string(),
            samples: vec![
                obj(&[
                    ("make", Value::from("Toyota")),
                    ("model", Value::from("Camry")),
                    ("year", Value::from(2020)),
                    ("mileage", Value::from(15000)),
                ]),
                obj(&[
                    ("make", Value::from("Honda")),
                    ("model", Value::from("Civic")),
                    ("year", Value::from(2019)),
                    ("mileage", Value::from(25000)),
                ]),
            ],
        },
        TrainingItem {
            class_name: "Book".to_string(),
            samples: vec![
                obj(&[
                    ("title", Value::from("1984")),
                    ("author", Value::from("Orwell")),
                    ("pages", Value::from(328)),
                    ("year", Value::from(1949)),
                ]),
                obj(&[
                    ("title", Value::from("Dune")),
                    ("author", Value::from("Herbert")),
                    ("pages", Value::from(412)),
                    ("year", Value::from(1965)),
                ]),
            ],
        },
    ];
    inventor.train(&training_data);
    for learned in &inventor.learned_patterns {
        println!(
            "Learned pattern {}: conventions={:?}, ranges={:?}",
            learned.class_name, learned.naming_conventions, learned.value_ranges
        );
    }

    let vehicle_data = vec![
        obj(&[
            ("make", Value::from("Tesla")),
            ("model", Value::from("Model 3")),
            ("year", Value::from(2022)),
            ("mileage", Value::from(5000)),
        ]),
        obj(&[
            ("make", Value::from("BMW")),
            ("model", Value::from("X5")),
            ("year", Value::from(2021)),
            ("mileage", Value::from(12000)),
        ]),
    ];
    let vehicle_class = inventor.invent_class(&vehicle_data, None);
    let car = inventor.create_instance_with_validation(
        &vehicle_class,
        obj(&[
            ("make", Value::from("Audi")),
            ("model", Value::from("A4")),
            ("year", Value::from(2023)),
            ("mileage", Value::from(3000)),
        ]),
        &vehicle_data,
    )?;
    println!("Created: {}", vehicle_class.name);
    println!("Instance: {}", car.repr());
    println!("JSON compatible: {:?}", to_json_compatible(&car.data));

    let recipe_data = vec![
        obj(&[
            ("name", Value::from("Pasta")),
            ("prep_time", Value::from(15)),
            ("cook_time", Value::from(20)),
            ("servings", Value::from(4)),
        ]),
        obj(&[
            ("name", Value::from("Salad")),
            ("prep_time", Value::from(10)),
            ("cook_time", Value::from(0)),
            ("servings", Value::from(2)),
        ]),
    ];
    let recipe_class = inventor.invent_class(&recipe_data, Some("Recipe"));
    let recipe = recipe_class.create_instance(obj(&[
        ("name", Value::from("Soup")),
        ("prep_time", Value::from(5)),
        ("cook_time", Value::from(30)),
        ("servings", Value::from(6)),
    ]))?;
    println!("Created: {}", recipe_class.name);
    println!("Instance: {}", recipe.repr());

    Ok(())
}

fn main() {
    if let Err(e) = demo_basic_and_pattern() {
        eprintln!("Error in basic/pattern demo: {e}");
    }
    if let Err(e) = demo_ml_style() {
        eprintln!("Error in ML demo: {e}");
    }
}
