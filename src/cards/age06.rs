//! Base set, age 6.

use super::prelude::*;

#[rustfmt::skip]
pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 56, name: "Industrialization", age: 6, color: Red,
        icons: [Some(Prosperity), Some(Industry), Some(Industry), None], featured: Industry,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 57, name: "Machine Tools", age: 6, color: Red,
        icons: [Some(Industry), Some(Industry), None, Some(Industry)], featured: Industry,
        effects: &[Todo],
    },
    CardDef {
        number: 58, name: "Canning", age: 6, color: Yellow,
        icons: [None, Some(Industry), Some(Health), Some(Industry)], featured: Industry,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 59, name: "Vaccination", age: 6, color: Yellow,
        icons: [Some(Health), Some(Industry), Some(Health), None], featured: Health,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 60, name: "Classification", age: 6, color: Green,
        icons: [Some(Concept), Some(Concept), Some(Concept), None], featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 61, name: "Metric System", age: 6, color: Green,
        icons: [None, Some(Industry), Some(Prosperity), Some(Prosperity)], featured: Prosperity,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 62, name: "Atomic Theory", age: 6, color: Blue,
        icons: [Some(Concept), Some(Concept), Some(Concept), None], featured: Concept,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 63, name: "Encyclopedia", age: 6, color: Blue,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Prosperity)], featured: Prosperity,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 64, name: "Democracy", age: 6, color: Purple,
        icons: [Some(Prosperity), Some(Concept), Some(Concept), None], featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 65, name: "Emancipation", age: 6, color: Purple,
        icons: [Some(Industry), Some(Concept), Some(Industry), None], featured: Industry,
        effects: &[TodoDemand, Todo],
    },
];
