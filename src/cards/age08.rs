//! Base set, age 8.

use super::prelude::*;

#[rustfmt::skip]
pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 76, name: "Flight", age: 8, color: Red,
        icons: [Some(Prosperity), None, Some(Efficiency), Some(Prosperity)], featured: Prosperity,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 77, name: "Mobility", age: 8, color: Red,
        icons: [None, Some(Industry), Some(Efficiency), Some(Industry)], featured: Industry,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 78, name: "Antibiotics", age: 8, color: Yellow,
        icons: [Some(Health), Some(Health), Some(Health), None], featured: Health,
        effects: &[Todo],
    },
    CardDef {
        number: 79, name: "Skyscrapers", age: 8, color: Yellow,
        icons: [None, Some(Industry), Some(Prosperity), Some(Prosperity)], featured: Prosperity,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 80, name: "Corporations", age: 8, color: Green,
        icons: [None, Some(Industry), Some(Industry), Some(Prosperity)], featured: Industry,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 81, name: "Mass Media", age: 8, color: Green,
        icons: [Some(Concept), None, Some(Efficiency), Some(Concept)], featured: Concept,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 82, name: "Quantum Theory", age: 8, color: Blue,
        icons: [Some(Efficiency), Some(Efficiency), Some(Efficiency), None], featured: Efficiency,
        effects: &[Todo],
    },
    CardDef {
        number: 83, name: "Rocketry", age: 8, color: Blue,
        icons: [Some(Efficiency), Some(Efficiency), Some(Efficiency), None], featured: Efficiency,
        effects: &[Todo],
    },
    CardDef {
        number: 84, name: "Empiricism", age: 8, color: Purple,
        icons: [Some(Concept), Some(Concept), Some(Concept), None], featured: Concept,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 85, name: "Socialism", age: 8, color: Purple,
        icons: [Some(Health), None, Some(Health), Some(Health)], featured: Health,
        effects: &[Todo, Todo],
    },
];
