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
        effects: &[
            Normal(|fx| {
                fx.draw_and(Tuck, 5)?;
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Red], Splay::Right)?;
                Ok(())
            }),
            Normal(|fx| {
                if let Some(color) = fx.may_choose_color(&fx.me().colors())? {
                    for card in fx.me().pile(color).first(2).cards() {
                        fx.put(Score, card)?;
                    }
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 47,
        name: "The Pirate Code",
        age: 5,
        color: Red,
        icons: [Some(Prosperity), Some(Industry), Some(Prosperity), None],
        featured: Prosperity,
        effects: &[
            Demand(|fx| {
                let to = Transfer(fx.demander().to_score());
                fx.must_several(2, to, |fx| fx.me().score_pile().ages(1..=4))?;
                Ok(())
            }),
            Normal(|fx| {
                if fx.transferred_by_demand() {
                    fx.must(Score, fx.me().top_cards().with(Prosperity).lowest())?;
                }
                Ok(())
            }),
        ],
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
        effects: &[Normal(|fx| {
            for _ in 0..2 {
                fx.draw_and(Tuck, 4)?;
            }
            if let Some(card) = fx.me().bottom(Yellow) {
                fx.put(Score, card)?;
                if fx.def(card)?.name == "Steam Engine" {
                    fx.junk_deck(6)?;
                }
            }
            Ok(())
        })],
    },
    CardDef {
        number: 50,
        name: "Banking",
        age: 5,
        color: Green,
        icons: [Some(Industry), Some(Prosperity), None, Some(Prosperity)],
        featured: Prosperity,
        effects: &[
            Demand(|fx| {
                let to = Transfer(fx.demander().to_board());
                let cards = fx.me().top_cards().with(Industry);
                if fx.must(to, cards.filter(|c| c.color != Green))?.is_some() {
                    fx.draw_and(Score, 5)?;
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
        number: 51,
        name: "Measurement",
        age: 5,
        color: Green,
        icons: [Some(Concept), Some(Health), Some(Concept), None],
        featured: Concept,
        effects: &[Normal(|fx| {
            if let Some(card) = fx.may(Reveal, fx.hand())? {
                fx.put(Return, card)?;
                let color = fx.def(card)?.color;
                fx.splay(color, Splay::Right)?;
                fx.draw(fx.me().pile_len(color) as u8)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 52,
        name: "Chemistry",
        age: 5,
        color: Blue,
        icons: [Some(Industry), Some(Concept), Some(Industry), None],
        featured: Industry,
        effects: &[
            Normal(|fx| {
                fx.may_splay(&[Blue], Splay::Right)?;
                Ok(())
            }),
            Normal(|fx| {
                fx.draw_and(Score, fx.me().highest_top() + 1)?;
                fx.must(Return, fx.me().score_pile())?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 53,
        name: "Physics",
        age: 5,
        color: Blue,
        icons: [Some(Industry), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Normal(|fx| {
            let mut colors = Vec::new();
            let mut any_alike = false;
            for _ in 0..3 {
                let card = fx.draw_and(Reveal, 6)?;
                let color = fx.def(card)?.color;
                any_alike |= colors.contains(&color);
                colors.push(color);
            }
            if any_alike {
                fx.all(Return, |fx| fx.hand())?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 54,
        name: "Astronomy",
        age: 5,
        color: Purple,
        icons: [Some(Prosperity), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                loop {
                    let card = fx.draw_and(Reveal, 6)?;
                    if ![Green, Blue].contains(&fx.def(card)?.color) {
                        return Ok(());
                    }
                    fx.put(Meld, card)?;
                }
            }),
            Normal(|fx| {
                let high = |color| fx.me().top(color).is_none_or(|card| card.age() >= 6);
                if [Red, Yellow, Green, Blue].into_iter().all(high) {
                    fx.claim(Universe)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 55,
        name: "Societies",
        age: 5,
        color: Purple,
        icons: [Some(Prosperity), None, Some(Concept), Some(Prosperity)],
        featured: Prosperity,
        effects: &[Demand(|fx| {
            let is_higher = |&color: &Color| {
                let theirs = fx.demander().top(color).map_or(0, |card| card.age());
                fx.me().top(color).is_some_and(|card| card.age() > theirs)
            };
            let higher = Color::ALL.into_iter().filter(is_higher);
            let cards: Vec<Card> = higher.filter_map(|color| fx.me().top(color)).collect();
            let to = Transfer(fx.demander().to_board());
            if fx.must(to, fx.these(&cards).with(Concept))?.is_some() {
                fx.draw(5)?;
            }
            Ok(())
        })],
    },
];
