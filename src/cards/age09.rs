//! Base set, age 9.

use super::prelude::*;
use crate::fx::{Flow, Fx};
use crate::state::Zone;

/// Offers to junk a whole deck, unless it is empty.
fn may_junk_deck(fx: &mut Fx, age: u8) -> Flow {
    if fx.state.len(Zone::Deck(age)) > 0 && fx.may_do()? {
        fx.junk_deck(age)?;
    }
    Ok(())
}

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 86,
        name: "Composites",
        age: 9,
        color: Red,
        icons: [Some(Industry), Some(Industry), None, Some(Industry)],
        featured: Industry,
        effects: &[Demand(|fx| {
            let all_but_one = fx.hand().count().saturating_sub(1);
            let to = Transfer(fx.demander().to_hand());
            fx.must_several(all_but_one, to, |fx| fx.hand())?;
            let to = Transfer(fx.demander().to_score());
            fx.must(to, fx.me().score_pile().highest())?;
            Ok(())
        })],
    },
    CardDef {
        number: 87,
        name: "Fission",
        age: 9,
        color: Red,
        icons: [None, Some(Efficiency), Some(Efficiency), Some(Efficiency)],
        featured: Efficiency,
        effects: &[
            Demand(|fx| {
                // Everybody has to be able to check whether it's red.
                let card = fx.draw_and(Reveal, 10)?;
                if fx.def(card)?.color == Red {
                    fx.all(Junk, |fx| {
                        let mut cards = fx.these(&[]);
                        for player in fx.everyone() {
                            cards = cards.and(player.hand()).and(player.score_pile());
                            for color in Color::ALL {
                                cards = cards.and(player.pile(color));
                            }
                        }
                        cards
                    })?;
                    fx.complete_dogma()?;
                }
                Ok(())
            }),
            Normal(|fx| {
                let mut tops = fx.these(&[]);
                for player in fx.everyone() {
                    tops = tops.and(player.top_cards());
                }
                fx.must(Return, tops.filter(|c| c.name != "Fission"))?;
                fx.draw(10)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 88,
        name: "Ecology",
        age: 9,
        color: Yellow,
        icons: [Some(Health), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                if fx.may(Return, fx.hand())?.is_some() {
                    fx.must(Score, fx.hand())?;
                    fx.draw(10)?;
                    fx.draw(10)?;
                }
                Ok(())
            }),
            Normal(|fx| may_junk_deck(fx, 10)),
        ],
    },
    CardDef {
        number: 89,
        name: "Suburbia",
        age: 9,
        color: Yellow,
        icons: [None, Some(Prosperity), Some(Health), Some(Health)],
        featured: Health,
        effects: &[
            Normal(|fx| {
                for _ in fx.may_any_number(Tuck, |fx| fx.hand())? {
                    fx.draw_and(Score, 1)?;
                }
                Ok(())
            }),
            Normal(|fx| may_junk_deck(fx, 9)),
        ],
    },
    CardDef {
        number: 90,
        name: "Collaboration",
        age: 9,
        color: Green,
        icons: [None, Some(Prosperity), Some(Efficiency), Some(Prosperity)],
        featured: Prosperity,
        effects: &[
            Demand(|fx| {
                let drawn = [fx.draw_and(Reveal, 9)?, fx.draw_and(Reveal, 9)?];
                let chosen = fx.as_demander(|fx| {
                    let to = Transfer(fx.me().to_board());
                    fx.must(to, fx.these(&drawn))
                })?;
                for card in drawn {
                    if Some(card) != chosen {
                        fx.put(Meld, card)?;
                    }
                }
                Ok(())
            }),
            Normal(|fx| {
                if fx.me().pile_len(Green) >= 10 {
                    fx.win(fx.me().player())?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 91,
        name: "Satellites",
        age: 9,
        color: Green,
        icons: [None, Some(Efficiency), Some(Efficiency), Some(Efficiency)],
        featured: Efficiency,
        effects: &[
            Normal(|fx| {
                fx.all(Return, |fx| fx.hand())?;
                fx.may_splay(&[Purple], Splay::Up)?;
                Ok(())
            }),
            Normal(|fx| {
                for _ in 0..3 {
                    fx.draw(8)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                if let Some(card) = fx.must(Meld, fx.hand())? {
                    fx.put(SelfExecute, card)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 92,
        name: "Computers",
        age: 9,
        color: Blue,
        icons: [Some(Efficiency), None, Some(Efficiency), Some(Industry)],
        featured: Efficiency,
        effects: &[
            Normal(|fx| {
                fx.may_splay(&[Red, Green], Splay::Up)?;
                Ok(())
            }),
            Normal(|fx| {
                let card = fx.draw_and(Meld, 10)?;
                fx.put(SelfExecute, card)
            }),
        ],
    },
    CardDef {
        number: 93,
        name: "Genetics",
        age: 9,
        color: Blue,
        icons: [Some(Concept), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Normal(|fx| {
            let card = fx.draw_and(Meld, 11)?;
            let color = fx.def(card)?.color;
            fx.all(Score, |fx| fx.me().pile(color).after_first(1))?;
            Ok(())
        })],
    },
    CardDef {
        number: 94,
        name: "Services",
        age: 9,
        color: Purple,
        icons: [None, Some(Health), Some(Health), Some(Health)],
        featured: Health,
        effects: &[Demand(|fx| {
            // Any value may be named, also one that gets nothing.
            let value = fx.as_demander(|fx| fx.choose_value(1..=11))?;
            let to = Transfer(fx.demander().to_hand());
            let given = fx.all(to, |fx| fx.me().score_pile().ages(value..=value))?;
            if !given.is_empty() {
                let tops = fx.demander().top_cards().filter(|c| !c.has(Health));
                fx.must(Transfer(fx.me().to_hand()), tops)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 95,
        name: "Specialization",
        age: 9,
        color: Purple,
        icons: [None, Some(Industry), Some(Health), Some(Industry)],
        featured: Industry,
        effects: &[
            Normal(|fx| {
                if let Some(card) = fx.must(Reveal, fx.hand())? {
                    let color = fx.def(card)?.color;
                    // Fixed beforehand: the cards beneath don't count.
                    let tops: Vec<_> = fx.opponents().filter_map(|p| p.top(color)).collect();
                    fx.all(Transfer(fx.me().to_hand()), |fx| fx.these(&tops))?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Yellow, Blue], Splay::Up)?;
                Ok(())
            }),
        ],
    },
];
