//! Base set, age 11.

use super::prelude::*;

#[rustfmt::skip]
pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 106, name: "Astrogeology", age: 11, color: Red,
        icons: [Some(Prosperity), None, Some(Industry), Some(Industry)], featured: Industry,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 107, name: "Fusion", age: 11, color: Red,
        icons: [Some(Efficiency), Some(Efficiency), Some(Efficiency), None], featured: Efficiency,
        effects: &[Todo],
    },
    CardDef {
        number: 108, name: "Near-Field Comm", age: 11, color: Yellow,
        icons: [None, Some(Prosperity), Some(Avatar), Some(Avatar)], featured: Avatar,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 109, name: "Reclamation", age: 11, color: Yellow,
        icons: [Some(Prosperity), Some(Health), None, Some(Health)], featured: Health,
        effects: &[Todo],
    },
    CardDef {
        number: 110, name: "Hypersonics", age: 11, color: Green,
        icons: [Some(Industry), Some(Industry), Some(Concept), None], featured: Industry,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 111, name: "Space Traffic", age: 11, color: Green,
        icons: [Some(Prosperity), Some(Prosperity), Some(Efficiency), None], featured: Prosperity,
        effects: &[Todo],
    },
    CardDef {
        number: 112, name: "Climatology", age: 11, color: Blue,
        icons: [Some(Health), None, Some(Health), Some(Health)], featured: Health,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 113, name: "Solar Sailing", age: 11, color: Blue,
        icons: [Some(Efficiency), Some(Concept), Some(Concept), None], featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 114, name: "Escapism", age: 11, color: Purple,
        icons: [Some(Avatar), None, Some(Avatar), Some(Avatar)], featured: Avatar,
        effects: &[Todo],
    },
    CardDef {
        number: 115, name: "Whataboutism", age: 11, color: Purple,
        icons: [Some(Concept), None, Some(Avatar), Some(Concept)], featured: Concept,
        effects: &[TodoDemand],
    },
];
