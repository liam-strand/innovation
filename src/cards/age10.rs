//! Base set, age 10.

use super::prelude::*;

#[rustfmt::skip]
pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 96, name: "Miniaturization", age: 10, color: Red,
        icons: [None, Some(Concept), Some(Efficiency), Some(Concept)], featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 97, name: "Robotics", age: 10, color: Red,
        icons: [None, Some(Industry), Some(Avatar), Some(Industry)], featured: Industry,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 98, name: "Globalization", age: 10, color: Yellow,
        icons: [None, Some(Industry), Some(Industry), Some(Industry)], featured: Industry,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 99, name: "Stem Cells", age: 10, color: Yellow,
        icons: [None, Some(Health), Some(Health), Some(Health)], featured: Health,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 100, name: "Databases", age: 10, color: Green,
        icons: [None, Some(Efficiency), Some(Efficiency), Some(Efficiency)], featured: Efficiency,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 101, name: "Self Service", age: 10, color: Green,
        icons: [None, Some(Prosperity), Some(Avatar), Some(Prosperity)], featured: Prosperity,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 102, name: "Bioengineering", age: 10, color: Blue,
        icons: [Some(Concept), Some(Efficiency), Some(Efficiency), None], featured: Efficiency,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 103, name: "Software", age: 10, color: Blue,
        icons: [Some(Efficiency), Some(Avatar), Some(Efficiency), None], featured: Efficiency,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 104, name: "A.I.", age: 10, color: Purple,
        icons: [Some(Concept), Some(Concept), Some(Efficiency), None], featured: Concept,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 105, name: "The Internet", age: 10, color: Purple,
        icons: [None, Some(Efficiency), Some(Avatar), Some(Avatar)], featured: Avatar,
        effects: &[Todo, Todo, Todo],
    },
];
