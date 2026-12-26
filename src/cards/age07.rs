//! Base set, age 7.

use super::prelude::*;

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 66,
        name: "Combustion",
        age: 7,
        color: Red,
        icons: [Some(Prosperity), Some(Prosperity), Some(Industry), None],
        featured: Prosperity,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 67,
        name: "Explosives",
        age: 7,
        color: Red,
        icons: [None, Some(Industry), Some(Industry), Some(Industry)],
        featured: Industry,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 68,
        name: "Refrigeration",
        age: 7,
        color: Yellow,
        icons: [None, Some(Health), Some(Health), Some(Prosperity)],
        featured: Health,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 69,
        name: "Sanitation",
        age: 7,
        color: Yellow,
        icons: [Some(Health), Some(Health), None, Some(Health)],
        featured: Health,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 70,
        name: "Bicycle",
        age: 7,
        color: Green,
        icons: [Some(Prosperity), Some(Prosperity), Some(Efficiency), None],
        featured: Prosperity,
        effects: &[Todo],
    },
    CardDef {
        number: 71,
        name: "Electricity",
        age: 7,
        color: Green,
        icons: [Some(Concept), Some(Industry), None, Some(Industry)],
        featured: Industry,
        effects: &[Todo],
    },
    CardDef {
        number: 72,
        name: "Evolution",
        age: 7,
        color: Blue,
        icons: [Some(Concept), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 73,
        name: "Publications",
        age: 7,
        color: Blue,
        icons: [None, Some(Concept), Some(Efficiency), Some(Concept)],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                fx.may_splay(&[Yellow, Blue], Splay::Up)?;
                Ok(())
            }),
            Normal(|fx| {
                fx.may_junk_or_restore_special()?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 74,
        name: "Lighting",
        age: 7,
        color: Purple,
        icons: [None, Some(Health), Some(Efficiency), Some(Health)],
        featured: Health,
        effects: &[Todo],
    },
    CardDef {
        number: 75,
        name: "Railroad",
        age: 7,
        color: Purple,
        icons: [Some(Efficiency), Some(Industry), Some(Efficiency), None],
        featured: Efficiency,
        effects: &[Todo, Todo, Todo],
    },
];
