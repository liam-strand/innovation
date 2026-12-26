//! Base set, age 6.

use super::prelude::*;
use crate::cards::CardId;
use crate::fx::Candidates;

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 56,
        name: "Industrialization",
        age: 6,
        color: Red,
        icons: [Some(Prosperity), Some(Industry), Some(Industry), None],
        featured: Industry,
        effects: &[
            Normal(|fx| {
                for _ in 0..3 {
                    fx.draw_and(Tuck, 6)?;
                }
                let me = fx.me().player();
                if fx.single_most(|p| p.icons(Efficiency) as i64) == Some(me)
                    && let Some(card) = fx.me().top(Red)
                {
                    fx.put(Return, card)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Red, Purple], Splay::Right)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 57,
        name: "Machine Tools",
        age: 6,
        color: Red,
        icons: [Some(Industry), Some(Industry), None, Some(Industry)],
        featured: Industry,
        effects: &[Normal(|fx| {
            let age = fx.me().score_pile().highest_value();
            fx.draw_and(Score, age)?;
            Ok(())
        })],
    },
    CardDef {
        number: 58,
        name: "Canning",
        age: 6,
        color: Yellow,
        icons: [None, Some(Industry), Some(Health), Some(Industry)],
        featured: Industry,
        effects: &[
            Normal(|fx| {
                if fx.may_do()? {
                    fx.draw_and(Tuck, 6)?;
                    // Scoring a top card uncovers another, so settle on them first.
                    let tops = fx.me().top_cards().filter(|c| !c.has(Industry)).cards();
                    fx.all(Score, |fx| fx.these(&tops))?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Yellow], Splay::Right)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 59,
        name: "Vaccination",
        age: 6,
        color: Yellow,
        icons: [Some(Health), Some(Industry), Some(Health), None],
        featured: Health,
        effects: &[
            Demand(|fx| {
                // The first card returned is the one chosen.
                let Some(card) = fx.must(Return, fx.me().score_pile())? else {
                    return Ok(());
                };
                let age = card.age();
                fx.all(Return, |fx| fx.me().score_pile().ages(age..=age))?;
                fx.draw_and(Meld, 6)?;
                Ok(())
            }),
            Normal(|fx| {
                let returned = |d: &crate::fx::Done| d.in_demand && d.how == Return;
                if fx.done_so_far().iter().any(returned) {
                    fx.draw_and(Meld, 7)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 60,
        name: "Classification",
        age: 6,
        color: Green,
        icons: [Some(Concept), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Normal(|fx| {
            let Some(card) = fx.must(Reveal, fx.hand())? else {
                return Ok(());
            };
            let color = fx.def(card)?.color;
            let to_me = Transfer(fx.me().to_hand());
            fx.all(to_me, |fx| {
                let theirs = fx.opponents().map(|p| p.hand());
                let theirs = theirs.fold(fx.these(&[]), Candidates::and);
                theirs.filter(|c| c.color == color)
            })?;
            fx.all(Meld, |fx| fx.hand().filter(|c| c.color == color))?;
            Ok(())
        })],
    },
    CardDef {
        number: 61,
        name: "Metric System",
        age: 6,
        color: Green,
        icons: [None, Some(Industry), Some(Prosperity), Some(Prosperity)],
        featured: Prosperity,
        effects: &[
            Normal(|fx| {
                if fx.me().splay(Green) == Some(Splay::Right) {
                    fx.may_splay(&Color::ALL, Splay::Right)?;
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
        number: 62,
        name: "Atomic Theory",
        age: 6,
        color: Blue,
        icons: [Some(Concept), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                fx.may_splay(&[Blue], Splay::Right)?;
                Ok(())
            }),
            Normal(|fx| {
                fx.draw_and(Meld, 7)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 63,
        name: "Encyclopedia",
        age: 6,
        color: Blue,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Prosperity)],
        featured: Prosperity,
        effects: &[
            Normal(|fx| {
                // Only values that are in the score pile make a difference.
                let values = fx.me().score_pile().values();
                if !values.is_empty() {
                    let age = fx.choose_value(values)?;
                    fx.may_all(Meld, |fx| fx.me().score_pile().ages(age..=age))?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.may(Junk, fx.available().ages(5..=7))?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 64,
        name: "Democracy",
        age: 6,
        color: Purple,
        icons: [Some(Prosperity), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Normal(|fx| {
            fx.may_any_number(Return, |fx| fx.hand())?;
            let done = fx.done_this_action_by(CardId::from_number(64).expect("in the base set"));
            let returned = |p| {
                let theirs = done.iter().filter(|d| d.by == p && d.how == Return);
                theirs.count()
            };
            let mine = returned(fx.me().player());
            if fx.opponents().all(|p| mine > returned(p.player())) {
                fx.draw_and(Score, 8)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 65,
        name: "Emancipation",
        age: 6,
        color: Purple,
        icons: [Some(Industry), Some(Concept), Some(Industry), None],
        featured: Industry,
        effects: &[
            Demand(|fx| {
                let to = Transfer(fx.demander().to_score());
                if fx.must(to, fx.hand())?.is_some() {
                    fx.draw(6)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Red, Purple], Splay::Right)?;
                Ok(())
            }),
        ],
    },
];
