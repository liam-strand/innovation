//! Base set, age 5.

use super::prelude::*;

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 46,
        name: "Coal",
        age: 5,
        color: Red,
        icons: [Some(Industry), Some(Industry), Some(Industry), None],
        featured: Industry,
        effects: &[Todo, Todo, Todo],
    },
    CardDef {
        number: 47,
        name: "The Pirate Code",
        age: 5,
        color: Red,
        icons: [Some(Prosperity), Some(Industry), Some(Prosperity), None],
        featured: Prosperity,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 48,
        name: "Statistics",
        age: 5,
        color: Yellow,
        icons: [Some(Health), Some(Concept), Some(Health), None],
        featured: Health,
        effects: &[
            Demand(|fx| {
                let value = fx.as_demander(|fx| fx.choose_value(1..=11))?;
                let to = Transfer(fx.me().to_hand());
                fx.all(to, |fx| fx.me().score_pile().ages(value..=value))?;
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Yellow], Splay::Right)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 49,
        name: "Steam Engine",
        age: 5,
        color: Yellow,
        icons: [None, Some(Industry), Some(Prosperity), Some(Industry)],
        featured: Industry,
        effects: &[Todo],
    },
    CardDef {
        number: 50,
        name: "Banking",
        age: 5,
        color: Green,
        icons: [Some(Industry), Some(Prosperity), None, Some(Prosperity)],
        featured: Prosperity,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 51,
        name: "Measurement",
        age: 5,
        color: Green,
        icons: [Some(Concept), Some(Health), Some(Concept), None],
        featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 52,
        name: "Chemistry",
        age: 5,
        color: Blue,
        icons: [Some(Industry), Some(Concept), Some(Industry), None],
        featured: Industry,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 53,
        name: "Physics",
        age: 5,
        color: Blue,
        icons: [Some(Industry), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 54,
        name: "Astronomy",
        age: 5,
        color: Purple,
        icons: [Some(Prosperity), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 55,
        name: "Societies",
        age: 5,
        color: Purple,
        icons: [Some(Prosperity), None, Some(Concept), Some(Prosperity)],
        featured: Prosperity,
        effects: &[TodoDemand],
    },
];
