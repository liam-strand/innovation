//! Base set, age 4.

use super::prelude::*;

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 36,
        name: "Colonialism",
        age: 4,
        color: Red,
        icons: [None, Some(Industry), Some(Concept), Some(Industry)],
        featured: Industry,
        effects: &[Normal(|fx| {
            loop {
                let card = fx.draw_and(Tuck, 3)?;
                let def = fx.def(card)?;
                if def.color == Green {
                    fx.junk_deck(5)?;
                }
                if !def.has(Prosperity) {
                    return Ok(());
                }
            }
        })],
    },
    CardDef {
        number: 37,
        name: "Gunpowder",
        age: 4,
        color: Red,
        icons: [None, Some(Industry), Some(Prosperity), Some(Industry)],
        featured: Industry,
        effects: &[
            Demand(|fx| {
                let to = Transfer(fx.demander().to_score());
                fx.must(to, fx.me().top_cards().with(Authority))?;
                Ok(())
            }),
            Normal(|fx| {
                if fx.transferred_by_demand() {
                    fx.draw_and(Score, 2)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 38,
        name: "Anatomy",
        age: 4,
        color: Yellow,
        icons: [Some(Health), Some(Health), Some(Health), None],
        featured: Health,
        effects: &[Demand(|fx| {
            if let Some(card) = fx.must(Return, fx.me().score_pile())? {
                let value = card.age();
                let tops = fx.me().top_cards().ages(value..=value);
                if fx.must(Return, tops)?.is_some() {
                    fx.junk_deck(4)?;
                }
            }
            Ok(())
        })],
    },
    CardDef {
        number: 39,
        name: "Perspective",
        age: 4,
        color: Yellow,
        icons: [None, Some(Concept), Some(Concept), Some(Health)],
        featured: Concept,
        effects: &[Normal(|fx| {
            if fx.may(Return, fx.hand())?.is_some() {
                let colors = fx.me().colors_with(Concept).len();
                fx.must_several(colors, Score, |fx| fx.hand())?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 40,
        name: "Invention",
        age: 4,
        color: Green,
        icons: [None, Some(Concept), Some(Concept), Some(Industry)],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                let left = |&c: &Color| fx.me().splay(c) == Some(Splay::Left);
                let colors: Vec<_> = Color::ALL.into_iter().filter(left).collect();
                if fx.may_splay(&colors, Splay::Right)?.is_some() {
                    fx.draw_and(Score, 4)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                if fx.me().splayed_colors().len() == 5 {
                    fx.claim(Wonder)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 41,
        name: "Navigation",
        age: 4,
        color: Green,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Prosperity)],
        featured: Prosperity,
        effects: &[Demand(|fx| {
            let to = Transfer(fx.demander().to_score());
            fx.must(to, fx.me().score_pile().ages(2..=3))?;
            Ok(())
        })],
    },
    CardDef {
        number: 42,
        name: "Experimentation",
        age: 4,
        color: Blue,
        icons: [None, Some(Concept), Some(Concept), Some(Concept)],
        featured: Concept,
        effects: &[Normal(|fx| {
            fx.draw_and(Meld, 5)?;
            Ok(())
        })],
    },
    CardDef {
        number: 43,
        name: "Printing Press",
        age: 4,
        color: Blue,
        icons: [None, Some(Concept), Some(Concept), Some(Prosperity)],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                if fx.may(Return, fx.me().score_pile())?.is_some() {
                    let purple = fx.me().top(Purple).map_or(0, Card::age);
                    fx.draw(purple + 2)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Blue], Splay::Right)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 44,
        name: "Enterprise",
        age: 4,
        color: Purple,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Prosperity)],
        featured: Prosperity,
        effects: &[
            Demand(|fx| {
                let to = Transfer(fx.demander().to_board());
                let tops = fx.me().top_cards().with(Prosperity);
                if fx.must(to, tops.filter(|c| c.color != Purple))?.is_some() {
                    fx.draw_and(Meld, 4)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Green], Splay::Right)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 45,
        name: "Reformation",
        age: 4,
        color: Purple,
        icons: [Some(Health), Some(Health), None, Some(Health)],
        featured: Health,
        effects: &[
            Normal(|fx| {
                fx.may_splay(&[Yellow, Purple], Splay::Right)?;
                Ok(())
            }),
            Normal(|fx| {
                let splayed = fx.me().splayed_colors().len();
                // `may_exactly` expects to be asked for at least one card.
                if splayed > 0 {
                    fx.may_exactly(splayed, Tuck, |fx| fx.hand())?;
                }
                Ok(())
            }),
        ],
    },
];
