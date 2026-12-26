//! Base set, age 2.

use super::prelude::*;
use crate::event::Place;
use crate::fx::Seat;

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 16,
        name: "Construction",
        age: 2,
        color: Red,
        icons: [Some(Authority), None, Some(Authority), Some(Authority)],
        featured: Authority,
        effects: &[
            Demand(|fx| {
                let to = Transfer(fx.demander().to_hand());
                fx.must_several(2, to, |fx| fx.hand())?;
                fx.draw(2)?;
                Ok(())
            }),
            Normal(|fx| {
                let five = |p: Seat| p.colors().len() == 5;
                if five(fx.me()) && !fx.opponents().any(five) {
                    fx.claim(Empire)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 17,
        name: "Road Building",
        age: 2,
        color: Red,
        icons: [Some(Authority), Some(Authority), None, Some(Authority)],
        featured: Authority,
        effects: &[Normal(|fx| {
            fx.must(Meld, fx.hand())?;
            // Nothing is left to choose from if nothing was melded first.
            if fx.may(Meld, fx.hand())?.is_none() {
                return Ok(());
            }
            let Some(red) = fx.me().top(Red) else {
                return Ok(());
            };
            if !fx.may_do()? {
                return Ok(());
            }
            let others: Vec<_> = fx.opponents().map(|p| p.player()).collect();
            if let Some(other) = fx.choose_player(&others)? {
                fx.put(Transfer(Place::Board(other)), red)?;
                if let Some(green) = fx.seat(other).top(Green) {
                    fx.put(Meld, green)?;
                }
            }
            Ok(())
        })],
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
        effects: &[
            Normal(|fx| {
                for _ in fx.me().colors_with(Health) {
                    fx.draw(2)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                let green = fx.hand().filter(|c| c.color == Green);
                if fx.may(Tuck, green)?.is_none() {
                    fx.junk_deck(2)?;
                    if let Some(card) = fx.top_card_named("Fermenting") {
                        fx.put(Junk, card)?;
                    }
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 20,
        name: "Currency",
        age: 2,
        color: Green,
        icons: [Some(Health), Some(Prosperity), None, Some(Prosperity)],
        featured: Prosperity,
        effects: &[Normal(|fx| {
            let returned = fx.may_any_number(Return, |fx| fx.hand())?;
            for _ in fx.these(&returned).values() {
                fx.draw_and(Score, 2)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 21,
        name: "Mapmaking",
        age: 2,
        color: Green,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Authority)],
        featured: Prosperity,
        effects: &[
            Demand(|fx| {
                let to = Transfer(fx.demander().to_score());
                fx.must(to, fx.me().score_pile().ages(1..=1))?;
                Ok(())
            }),
            Normal(|fx| {
                if fx.transferred_by_demand() {
                    fx.draw_and(Score, 1)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 22,
        name: "Calendar",
        age: 2,
        color: Blue,
        icons: [None, Some(Health), Some(Health), Some(Concept)],
        featured: Health,
        effects: &[Normal(|fx| {
            if fx.me().score_pile().count() > fx.hand().count() {
                fx.draw(3)?;
                fx.draw(3)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 23,
        name: "Mathematics",
        age: 2,
        color: Blue,
        icons: [None, Some(Concept), Some(Prosperity), Some(Concept)],
        featured: Concept,
        effects: &[Normal(|fx| {
            if let Some(card) = fx.may(Return, fx.hand())? {
                fx.draw_and(Meld, card.age() + 1)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 24,
        name: "Monotheism",
        age: 2,
        color: Purple,
        icons: [None, Some(Authority), Some(Authority), Some(Authority)],
        featured: Authority,
        effects: &[
            Demand(|fx| {
                let theirs = fx.demander().colors();
                let tops = fx.me().top_cards();
                let new_color = tops.filter(|c| !theirs.contains(&c.color));
                let to = Transfer(fx.demander().to_score());
                if fx.must(to, new_color)?.is_some() {
                    fx.draw_and(Tuck, 1)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.draw_and(Tuck, 1)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 25,
        name: "Philosophy",
        age: 2,
        color: Purple,
        icons: [None, Some(Concept), Some(Concept), Some(Concept)],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                fx.may_splay(&Color::ALL, Splay::Left)?;
                Ok(())
            }),
            Normal(|fx| {
                fx.may(Score, fx.hand())?;
                Ok(())
            }),
        ],
    },
];
