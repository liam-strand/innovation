//! Base set, age 3.

use super::prelude::*;

#[rustfmt::skip]
pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 26, name: "Engineering", age: 3, color: Red,
        icons: [Some(Authority), None, Some(Concept), Some(Authority)], featured: Authority,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 27, name: "Optics", age: 3, color: Red,
        icons: [Some(Prosperity), Some(Prosperity), Some(Prosperity), None], featured: Prosperity,
        effects: &[Todo],
    },
    CardDef {
        number: 28, name: "Machinery", age: 3, color: Yellow,
        icons: [Some(Health), Some(Health), None, Some(Authority)], featured: Health,
        effects: &[TodoDemand, Todo, Todo],
    },
    CardDef {
        number: 29, name: "Medicine", age: 3, color: Yellow,
        icons: [Some(Prosperity), Some(Health), Some(Health), None], featured: Health,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 30, name: "Compass", age: 3, color: Green,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Health)], featured: Prosperity,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 31, name: "Paper", age: 3, color: Green,
        icons: [None, Some(Concept), Some(Concept), Some(Prosperity)], featured: Concept,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 32, name: "Alchemy", age: 3, color: Blue,
        icons: [None, Some(Health), Some(Authority), Some(Authority)], featured: Authority,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 33, name: "Translation", age: 3, color: Blue,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Prosperity)], featured: Prosperity,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 34, name: "Education", age: 3, color: Purple,
        icons: [Some(Concept), Some(Concept), Some(Concept), None], featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 35, name: "Feudalism", age: 3, color: Purple,
        icons: [None, Some(Authority), Some(Health), Some(Authority)], featured: Authority,
        effects: &[TodoDemand, Todo],
    },
];
