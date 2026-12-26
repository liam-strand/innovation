//! Base set, age 8.

use super::prelude::*;
use crate::cards::MAX_AGE;

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 76,
        name: "Flight",
        age: 8,
        color: Red,
        icons: [Some(Prosperity), None, Some(Efficiency), Some(Prosperity)],
        featured: Prosperity,
        effects: &[
            Normal(|fx| {
                if fx.me().splay(Red) == Some(Splay::Up) {
                    fx.may_splay(&Color::ALL, Splay::Up)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Red], Splay::Up)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 77,
        name: "Mobility",
        age: 8,
        color: Red,
        icons: [None, Some(Industry), Some(Efficiency), Some(Industry)],
        featured: Industry,
        effects: &[Demand(|fx| {
            let to = Transfer(fx.demander().to_score());
            // Worked out first, as moving a card uncovers another one.
            let eligible = fx.me().top_cards();
            let eligible = eligible
                .filter(|c| c.color != Red && !c.has(Industry))
                .cards();
            let moved = fx.must_several(2, to, |fx| {
                let tops = fx.me().top_cards().cards();
                let left: Vec<_> = eligible
                    .iter()
                    .copied()
                    .filter(|c| tops.contains(c))
                    .collect();
                fx.these(&left).highest()
            })?;
            if !moved.is_empty() {
                fx.draw(8)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 78,
        name: "Antibiotics",
        age: 8,
        color: Yellow,
        icons: [Some(Health), Some(Health), Some(Health), None],
        featured: Health,
        effects: &[Normal(|fx| {
            let returned = fx.may_up_to(3, Return, |fx| fx.hand())?;
            for _ in fx.these(&returned).values() {
                fx.draw(8)?;
                fx.draw(8)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 79,
        name: "Skyscrapers",
        age: 8,
        color: Yellow,
        icons: [None, Some(Industry), Some(Prosperity), Some(Prosperity)],
        featured: Prosperity,
        effects: &[Demand(|fx| {
            let to = Transfer(fx.demander().to_board());
            let tops = fx.me().top_cards();
            let eligible = tops.filter(|c| c.color != Yellow && c.has(Efficiency));
            let Some(card) = fx.must(to, eligible)? else {
                return Ok(());
            };
            let color = fx.def(card)?.color;
            if let Some(next) = fx.me().top(color) {
                fx.put(Score, next)?;
            }
            fx.all(Return, |fx| fx.me().pile(color))?;
            if let Some(skyscrapers) = fx.top_card_named("Skyscrapers") {
                fx.put(Transfer(fx.demander().to_hand()), skyscrapers)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 80,
        name: "Corporations",
        age: 8,
        color: Green,
        icons: [None, Some(Industry), Some(Industry), Some(Prosperity)],
        featured: Industry,
        effects: &[
            Demand(|fx| {
                let to = Transfer(fx.demander().to_score());
                let tops = fx.me().top_cards();
                let eligible = tops.filter(|c| c.color != Green && c.has(Industry));
                if fx.must(to, eligible)?.is_some() {
                    fx.draw_and(Meld, 8)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.draw_and(Meld, 8)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 81,
        name: "Mass Media",
        age: 8,
        color: Green,
        icons: [Some(Concept), None, Some(Efficiency), Some(Concept)],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                if fx.may(Return, fx.hand())?.is_some() {
                    let value = fx.choose_value(1..=MAX_AGE)?;
                    fx.all(Return, |fx| {
                        let piles = fx.everyone().map(|p| p.score_pile());
                        let cards = piles.fold(fx.these(&[]), |all, pile| all.and(pile));
                        cards.ages(value..=value)
                    })?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Purple], Splay::Up)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 82,
        name: "Quantum Theory",
        age: 8,
        color: Blue,
        icons: [Some(Efficiency), Some(Efficiency), Some(Efficiency), None],
        featured: Efficiency,
        effects: &[Normal(|fx| {
            if fx.may_up_to(2, Return, |fx| fx.hand())?.len() == 2 {
                fx.draw(10)?;
                fx.draw_and(Score, 10)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 83,
        name: "Rocketry",
        age: 8,
        color: Blue,
        icons: [Some(Efficiency), Some(Efficiency), Some(Efficiency), None],
        featured: Efficiency,
        effects: &[Normal(|fx| {
            let count = fx.me().colors_with(Efficiency).len();
            fx.must_several(count, Return, |fx| {
                let piles = fx.opponents().map(|p| p.score_pile());
                piles.fold(fx.these(&[]), |all, pile| all.and(pile))
            })?;
            Ok(())
        })],
    },
    CardDef {
        number: 84,
        name: "Empiricism",
        age: 8,
        color: Purple,
        icons: [Some(Concept), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                let mut colors = Color::ALL.to_vec();
                let mut chosen = Vec::new();
                for _ in 0..2 {
                    if let Some(color) = fx.choose_color(&colors)? {
                        colors.retain(|&c| c != color);
                        chosen.push(color);
                    }
                }
                let card = fx.draw_and(Reveal, 9)?;
                let color = fx.def(card)?.color;
                if chosen.contains(&color) {
                    fx.put(Meld, card)?;
                    fx.splay(color, Splay::Up)?;
                } else {
                    fx.unsplay(color)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                if fx.me().icons(Concept) >= 20 {
                    fx.win(fx.me().player())?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 85,
        name: "Socialism",
        age: 8,
        color: Purple,
        icons: [Some(Health), None, Some(Health), Some(Health)],
        featured: Health,
        effects: &[
            Normal(|fx| {
                if fx.may(Tuck, fx.me().top_cards())?.is_some() {
                    fx.all(Tuck, |fx| fx.hand())?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.may(Junk, fx.available().ages(8..=10))?;
                Ok(())
            }),
        ],
    },
];
