//! Base set, age 4.

use super::prelude::*;

#[rustfmt::skip]
pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 36, name: "Colonialism", age: 4, color: Red,
        icons: [None, Some(Industry), Some(Concept), Some(Industry)], featured: Industry,
        effects: &[Todo],
    },
    CardDef {
        number: 37, name: "Gunpowder", age: 4, color: Red,
        icons: [None, Some(Industry), Some(Prosperity), Some(Industry)], featured: Industry,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 38, name: "Anatomy", age: 4, color: Yellow,
        icons: [Some(Health), Some(Health), Some(Health), None], featured: Health,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 39, name: "Perspective", age: 4, color: Yellow,
        icons: [None, Some(Concept), Some(Concept), Some(Health)], featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 40, name: "Invention", age: 4, color: Green,
        icons: [None, Some(Concept), Some(Concept), Some(Industry)], featured: Concept,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 41, name: "Navigation", age: 4, color: Green,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Prosperity)], featured: Prosperity,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 42, name: "Experimentation", age: 4, color: Blue,
        icons: [None, Some(Concept), Some(Concept), Some(Concept)], featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 43, name: "Printing Press", age: 4, color: Blue,
        icons: [None, Some(Concept), Some(Concept), Some(Prosperity)], featured: Concept,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 44, name: "Enterprise", age: 4, color: Purple,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Prosperity)], featured: Prosperity,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 45, name: "Reformation", age: 4, color: Purple,
        icons: [Some(Health), Some(Health), None, Some(Health)], featured: Health,
        effects: &[Todo, Todo],
    },
];
