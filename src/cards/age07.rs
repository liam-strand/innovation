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
        effects: &[
            Demand(|fx| {
                let count = fx.demander().colors_with(Prosperity).len();
                let to = Transfer(fx.demander().to_score());
                fx.must_several(count, to, |fx| fx.me().score_pile())?;
                Ok(())
            }),
            Normal(|fx| {
                if let Some(card) = fx.me().bottom(Red) {
                    fx.put(Return, card)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 67,
        name: "Explosives",
        age: 7,
        color: Red,
        icons: [None, Some(Industry), Some(Industry), Some(Industry)],
        featured: Industry,
        effects: &[Demand(|fx| {
            let to = Transfer(fx.demander().to_hand());
            let given = fx.must_several(3, to, |fx| fx.hand().highest())?;
            if !given.is_empty() && fx.hand().is_empty() {
                fx.draw(7)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 68,
        name: "Refrigeration",
        age: 7,
        color: Yellow,
        icons: [None, Some(Health), Some(Health), Some(Prosperity)],
        featured: Health,
        effects: &[
            Demand(|fx| {
                let count = fx.hand().count().saturating_sub(1);
                fx.must_several(count, Return, |fx| fx.hand())?;
                Ok(())
            }),
            Normal(|fx| {
                fx.may(Score, fx.hand())?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 69,
        name: "Sanitation",
        age: 7,
        color: Yellow,
        icons: [Some(Health), Some(Health), None, Some(Health)],
        featured: Health,
        effects: &[
            Demand(|fx| {
                // My lowest card from before theirs arrive; 0 if I have none.
                let values = fx.demander().hand().values();
                let lowest = values.first().copied().unwrap_or(0);
                let mine = Side {
                    cards: &|fx| fx.hand().highest(),
                    count: 2,
                    to: fx.demander().to_hand(),
                };
                let theirs = Side {
                    cards: &|fx| fx.demander().hand().ages(lowest..=lowest),
                    count: 1,
                    to: fx.me().to_hand(),
                };
                fx.exchange(mine, theirs)?;
                Ok(())
            }),
            Normal(|fx| {
                let age = fx.choose_value([7, 8])?;
                fx.junk_deck(age)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 70,
        name: "Bicycle",
        age: 7,
        color: Green,
        icons: [Some(Prosperity), Some(Prosperity), Some(Efficiency), None],
        featured: Prosperity,
        effects: &[Normal(|fx| {
            let empty = fx.hand().is_empty() && fx.me().score_pile().is_empty();
            if empty || !fx.may_do()? {
                return Ok(());
            }
            let mine = Side {
                cards: &|fx| fx.hand(),
                count: ALL,
                to: fx.me().to_score(),
            };
            let theirs = Side {
                cards: &|fx| fx.me().score_pile(),
                count: ALL,
                to: fx.me().to_hand(),
            };
            fx.exchange(mine, theirs)?;
            Ok(())
        })],
    },
    CardDef {
        number: 71,
        name: "Electricity",
        age: 7,
        color: Green,
        icons: [Some(Concept), Some(Industry), None, Some(Industry)],
        featured: Industry,
        effects: &[Normal(|fx| {
            let tops = fx.me().top_cards().filter(|c| !c.has(Industry)).cards();
            let returned = fx.all(Return, |fx| fx.these(&tops))?;
            for _ in returned {
                fx.draw(8)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 72,
        name: "Evolution",
        age: 7,
        color: Blue,
        icons: [Some(Concept), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Normal(|fx| {
            match fx.may_choose_alternative(2)? {
                Some(1) => {
                    fx.draw_and(Score, 8)?;
                    fx.must(Return, fx.me().score_pile())?;
                }
                Some(_) => {
                    fx.draw(fx.me().score_pile().highest_value() + 1)?;
                }
                None => {}
            }
            Ok(())
        })],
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
        effects: &[Normal(|fx| {
            let tucked = fx.may_up_to(3, Tuck, |fx| fx.hand())?;
            let mut values: Vec<u8> = tucked.iter().map(|c| c.age()).collect();
            values.sort();
            values.dedup();
            for _ in values {
                fx.draw_and(Score, 7)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 75,
        name: "Railroad",
        age: 7,
        color: Purple,
        icons: [Some(Efficiency), Some(Industry), Some(Efficiency), None],
        featured: Efficiency,
        effects: &[
            Normal(|fx| {
                fx.all(Return, |fx| fx.hand())?;
                Ok(())
            }),
            Normal(|fx| {
                for _ in 0..3 {
                    fx.draw(6)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                let right = |&c: &Color| fx.me().splay(c) == Some(Splay::Right);
                let colors: Vec<Color> = Color::ALL.into_iter().filter(right).collect();
                fx.may_splay(&colors, Splay::Up)?;
                Ok(())
            }),
        ],
    },
];
