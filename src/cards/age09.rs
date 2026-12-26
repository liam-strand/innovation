//! Base set, age 9.

use super::prelude::*;

#[rustfmt::skip]
pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 86, name: "Composites", age: 9, color: Red,
        icons: [Some(Industry), Some(Industry), None, Some(Industry)], featured: Industry,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 87, name: "Fission", age: 9, color: Red,
        icons: [None, Some(Efficiency), Some(Efficiency), Some(Efficiency)], featured: Efficiency,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 88, name: "Ecology", age: 9, color: Yellow,
        icons: [Some(Health), Some(Concept), Some(Concept), None], featured: Concept,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 89, name: "Suburbia", age: 9, color: Yellow,
        icons: [None, Some(Prosperity), Some(Health), Some(Health)], featured: Health,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 90, name: "Collaboration", age: 9, color: Green,
        icons: [None, Some(Prosperity), Some(Efficiency), Some(Prosperity)], featured: Prosperity,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 91, name: "Satellites", age: 9, color: Green,
        icons: [None, Some(Efficiency), Some(Efficiency), Some(Efficiency)], featured: Efficiency,
        effects: &[Todo, Todo, Todo],
    },
    CardDef {
        number: 92, name: "Computers", age: 9, color: Blue,
        icons: [Some(Efficiency), None, Some(Efficiency), Some(Industry)], featured: Efficiency,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 93, name: "Genetics", age: 9, color: Blue,
        icons: [Some(Concept), Some(Concept), Some(Concept), None], featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 94, name: "Services", age: 9, color: Purple,
        icons: [None, Some(Health), Some(Health), Some(Health)], featured: Health,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 95, name: "Specialization", age: 9, color: Purple,
        icons: [None, Some(Industry), Some(Health), Some(Industry)], featured: Industry,
        effects: &[Todo, Todo],
    },
];
