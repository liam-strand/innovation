//! Base set, age 11.

use super::prelude::*;

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 106,
        name: "Astrogeology",
        age: 11,
        color: Red,
        icons: [Some(Prosperity), None, Some(Industry), Some(Industry)],
        featured: Industry,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 107,
        name: "Fusion",
        age: 11,
        color: Red,
        icons: [Some(Efficiency), Some(Efficiency), Some(Efficiency), None],
        featured: Efficiency,
        effects: &[Todo],
    },
    CardDef {
        number: 108,
        name: "Near-Field Comm",
        age: 11,
        color: Yellow,
        icons: [None, Some(Prosperity), Some(Avatar), Some(Avatar)],
        featured: Avatar,
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 109,
        name: "Reclamation",
        age: 11,
        color: Yellow,
        icons: [Some(Prosperity), Some(Health), None, Some(Health)],
        featured: Health,
        effects: &[Todo],
    },
    CardDef {
        number: 110,
        name: "Hypersonics",
        age: 11,
        color: Green,
        icons: [Some(Industry), Some(Industry), Some(Concept), None],
        featured: Industry,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 111,
        name: "Space Traffic",
        age: 11,
        color: Green,
        icons: [Some(Prosperity), Some(Prosperity), Some(Efficiency), None],
        featured: Prosperity,
        effects: &[Normal(|fx| {
            loop {
                let card = fx.draw(11)?;
                let color = fx.def(card)?.color;
                let above = fx.me().bottom(color);
                fx.put(Tuck, card)?;
                if above.is_some_and(|c| c.age() == 11) {
                    return fx.lose();
                }
                fx.all(Score, |fx| fx.me().pile(color).after_first(5))?;
                fx.splay(color, Splay::Aslant)?;
                let mine = fx.me().points();
                if fx.opponents().all(|p| p.points() <= mine) {
                    return Ok(());
                }
            }
        })],
    },
    CardDef {
        number: 112,
        name: "Climatology",
        age: 11,
        color: Blue,
        icons: [Some(Health), None, Some(Health), Some(Health)],
        featured: Health,
        effects: &[
            Demand(|fx| {
                let others = Icon::ALL.into_iter().filter(|&i| i != Health);
                let others: Vec<_> = others.collect();
                let icon = fx.as_demander(|fx| fx.choose_icon(&others))?;
                // Cards uncovered on the way don't count.
                let tops = fx.me().top_cards().cards();
                fx.must_several(2, Return, |fx| fx.these(&tops).with(icon))?;
                Ok(())
            }),
            Normal(|fx| {
                if let Some(card) = fx.must(Return, fx.me().top_cards())? {
                    fx.all(Return, |fx| fx.me().score_pile().ages(card.age()..=11))?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 113,
        name: "Solar Sailing",
        age: 11,
        color: Blue,
        icons: [Some(Efficiency), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Todo],
    },
    CardDef {
        number: 114,
        name: "Escapism",
        age: 11,
        color: Purple,
        icons: [Some(Avatar), None, Some(Avatar), Some(Avatar)],
        featured: Avatar,
        effects: &[Todo],
    },
    CardDef {
        number: 115,
        name: "Whataboutism",
        age: 11,
        color: Purple,
        icons: [Some(Concept), None, Some(Avatar), Some(Concept)],
        featured: Concept,
        effects: &[TodoDemand],
    },
];
