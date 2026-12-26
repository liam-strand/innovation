//! Base set, age 2.

use super::prelude::*;

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 16,
        name: "Construction",
        age: 2,
        color: Red,
        icons: [Some(Authority), None, Some(Authority), Some(Authority)],
        featured: Authority,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 17,
        name: "Road Building",
        age: 2,
        color: Red,
        icons: [Some(Authority), Some(Authority), None, Some(Authority)],
        featured: Authority,
        effects: &[Todo],
    },
    CardDef {
        number: 18,
        name: "Canal Building",
        age: 2,
        color: Yellow,
        icons: [None, Some(Prosperity), Some(Health), Some(Prosperity)],
        featured: Prosperity,
        effects: &[Normal(|fx| {
            let hand = fx.hand().highest_value();
            let score = fx.me().score_pile().highest_value();
            match fx.may_choose_alternative(2)? {
                Some(1) => {
                    let mine = Side {
                        cards: &|fx| fx.hand().ages(hand..=hand),
                        count: ALL,
                        to: fx.me().to_score(),
                    };
                    let theirs = Side {
                        cards: &|fx| fx.me().score_pile().ages(score..=score),
                        count: ALL,
                        to: fx.me().to_hand(),
                    };
                    fx.exchange(mine, theirs)?;
                }
                Some(_) => {
                    fx.junk_deck(3)?;
                }
                None => {}
            }
            Ok(())
        })],
    },
    CardDef {
        number: 19,
        name: "Fermenting",
        age: 2,
        color: Yellow,
        icons: [Some(Health), Some(Health), None, Some(Authority)],
        featured: Health,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 20,
        name: "Currency",
        age: 2,
        color: Green,
        icons: [Some(Health), Some(Prosperity), None, Some(Prosperity)],
        featured: Prosperity,
        effects: &[Todo],
    },
    CardDef {
        number: 21,
        name: "Mapmaking",
        age: 2,
        color: Green,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Authority)],
        featured: Prosperity,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 22,
        name: "Calendar",
        age: 2,
        color: Blue,
        icons: [None, Some(Health), Some(Health), Some(Concept)],
        featured: Health,
        effects: &[Todo],
    },
    CardDef {
        number: 23,
        name: "Mathematics",
        age: 2,
        color: Blue,
        icons: [None, Some(Concept), Some(Prosperity), Some(Concept)],
        featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 24,
        name: "Monotheism",
        age: 2,
        color: Purple,
        icons: [None, Some(Authority), Some(Authority), Some(Authority)],
        featured: Authority,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 25,
        name: "Philosophy",
        age: 2,
        color: Purple,
        icons: [None, Some(Concept), Some(Concept), Some(Concept)],
        featured: Concept,
        effects: &[Todo, Todo],
    },
];
