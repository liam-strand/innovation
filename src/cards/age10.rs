//! Base set, age 10.

use super::prelude::*;
use crate::fx::Candidates;

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 96,
        name: "Miniaturization",
        age: 10,
        color: Red,
        icons: [None, Some(Concept), Some(Efficiency), Some(Concept)],
        featured: Concept,
        effects: &[Normal(|fx| {
            match fx.must(Return, fx.hand())?.map(|card| card.age()) {
                Some(10) => {
                    for _ in fx.me().score_pile().values() {
                        fx.draw(10)?;
                    }
                }
                Some(11) => {
                    fx.junk_deck(11)?;
                }
                _ => {}
            }
            Ok(())
        })],
    },
    CardDef {
        number: 97,
        name: "Robotics",
        age: 10,
        color: Red,
        icons: [None, Some(Industry), Some(Avatar), Some(Industry)],
        featured: Industry,
        effects: &[
            Normal(|fx| {
                if let Some(card) = fx.me().top(Green) {
                    fx.put(Score, card)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                let card = fx.draw_and(Meld, 10)?;
                let def = fx.def(card)?;
                if def.has(Industry) || def.has(Efficiency) {
                    fx.put(SelfExecute, card)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 98,
        name: "Globalization",
        age: 10,
        color: Yellow,
        icons: [None, Some(Industry), Some(Industry), Some(Industry)],
        featured: Industry,
        effects: &[
            Demand(|fx| {
                fx.must(Return, fx.me().top_cards().with(Health))?;
                Ok(())
            }),
            Normal(|fx| {
                fx.draw_and(Meld, 11)?;
                if fx.everyone().all(|p| p.icons(Health) <= p.icons(Industry))
                    && let Some(winner) = fx.single_most(|p| p.points().into())
                {
                    fx.win(winner)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 99,
        name: "Stem Cells",
        age: 10,
        color: Yellow,
        icons: [None, Some(Health), Some(Health), Some(Health)],
        featured: Health,
        effects: &[
            Normal(|fx| {
                fx.may_all(Score, |fx| fx.hand())?;
                Ok(())
            }),
            Normal(|fx| {
                fx.draw(11)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 100,
        name: "Databases",
        age: 10,
        color: Green,
        icons: [None, Some(Efficiency), Some(Efficiency), Some(Efficiency)],
        featured: Efficiency,
        effects: &[Demand(|fx| {
            let highest = fx.me().standard_achievements().highest_value();
            fx.must_several(highest.into(), Return, |fx| fx.me().score_pile())?;
            Ok(())
        })],
    },
    CardDef {
        number: 101,
        name: "Self Service",
        age: 10,
        color: Green,
        icons: [None, Some(Prosperity), Some(Avatar), Some(Prosperity)],
        featured: Prosperity,
        effects: &[
            Normal(|fx| {
                let mine = fx.me().achievements();
                if fx.opponents().all(|p| mine >= 2 * p.achievements()) {
                    fx.win(fx.me().player())?;
                }
                Ok(())
            }),
            Normal(|fx| {
                let others = fx.me().top_cards().filter(|c| c.name != "Self Service");
                fx.must(SelfExecute, others)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 102,
        name: "Bioengineering",
        age: 10,
        color: Blue,
        icons: [Some(Concept), Some(Efficiency), Some(Efficiency), None],
        featured: Efficiency,
        effects: &[
            Normal(|fx| {
                let theirs = fx.opponents().map(|p| p.top_cards().with(Health));
                if let Some(cards) = theirs.reduce(Candidates::and) {
                    fx.must(Score, cards)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                if fx.everyone().any(|p| p.icons(Health) < 2)
                    && let Some(winner) = fx.single_most(|p| p.icons(Health) as i64)
                {
                    fx.win(winner)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 103,
        name: "Software",
        age: 10,
        color: Blue,
        icons: [Some(Efficiency), Some(Avatar), Some(Efficiency), None],
        featured: Efficiency,
        effects: &[
            Normal(|fx| {
                fx.draw_and(Score, 10)?;
                Ok(())
            }),
            Normal(|fx| {
                fx.draw_and(Meld, 9)?;
                let second = fx.draw_and(Meld, 9)?;
                fx.put(SelfExecute, second)
            }),
        ],
    },
    CardDef {
        number: 104,
        name: "A.I.",
        age: 10,
        color: Purple,
        icons: [Some(Concept), Some(Concept), Some(Efficiency), None],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                fx.draw_and(Score, 10)?;
                Ok(())
            }),
            Normal(|fx| {
                let is_top = |name| fx.top_card_named(name).is_some();
                if is_top("Robotics")
                    && is_top("Software")
                    && let Some(winner) = fx.single_most(|p| -(p.points() as i64))
                {
                    fx.win(winner)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 105,
        name: "The Internet",
        age: 10,
        color: Purple,
        icons: [None, Some(Efficiency), Some(Avatar), Some(Avatar)],
        featured: Avatar,
        effects: &[
            Normal(|fx| {
                fx.may_splay(&[Green], Splay::Up)?;
                Ok(())
            }),
            Normal(|fx| {
                fx.draw_and(Score, 10)?;
                Ok(())
            }),
            Normal(|fx| {
                fx.draw_and(Meld, 10)?;
                fx.draw_and(Meld, 10)?;
                Ok(())
            }),
        ],
    },
];
