//! Base set, age 3.

use super::prelude::*;

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 26,
        name: "Engineering",
        age: 3,
        color: Red,
        icons: [Some(Authority), None, Some(Concept), Some(Authority)],
        featured: Authority,
        effects: &[
            Demand(|fx| {
                let cards = fx.me().top_cards().with(Authority).cards();
                let to = Transfer(fx.demander().to_score());
                fx.all(to, |fx| fx.these(&cards))?;
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Red], Splay::Left)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 27,
        name: "Optics",
        age: 3,
        color: Red,
        icons: [Some(Prosperity), Some(Prosperity), Some(Prosperity), None],
        featured: Prosperity,
        effects: &[Normal(|fx| {
            let card = fx.draw_and(Meld, 3)?;
            if fx.def(card)?.has(Prosperity) {
                fx.draw_and(Score, 4)?;
                return Ok(());
            }
            let mine = fx.me().points();
            let poorer = fx.opponents().filter(|p| p.points() < mine);
            let poorer: Vec<_> = poorer.map(|p| p.player()).collect();
            if let Some(player) = fx.choose_player(&poorer)? {
                let to = Transfer(fx.seat(player).to_score());
                fx.must(to, fx.me().score_pile())?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 28,
        name: "Machinery",
        age: 3,
        color: Yellow,
        icons: [Some(Health), Some(Health), None, Some(Authority)],
        featured: Health,
        effects: &[
            Demand(|fx| {
                let highest = fx.demander().hand().highest_value();
                let mine = Side {
                    cards: &|fx| fx.hand(),
                    count: ALL,
                    to: fx.demander().to_hand(),
                };
                let theirs = Side {
                    cards: &|fx| fx.demander().hand().ages(highest..=highest),
                    count: ALL,
                    to: fx.me().to_hand(),
                };
                fx.exchange(mine, theirs)?;
                Ok(())
            }),
            Normal(|fx| {
                fx.must(Score, fx.hand().with(Authority))?;
                Ok(())
            }),
            Normal(|fx| {
                fx.may_splay(&[Red], Splay::Left)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 29,
        name: "Medicine",
        age: 3,
        color: Yellow,
        icons: [Some(Prosperity), Some(Health), Some(Health), None],
        featured: Health,
        effects: &[
            Demand(|fx| {
                // The card that arrives first mustn't count as the lowest.
                let lowest = fx.demander().score_pile().values().first().copied();
                let lowest = lowest.unwrap_or(0);
                let mine = Side {
                    cards: &|fx| fx.me().score_pile().highest(),
                    count: 1,
                    to: fx.demander().to_score(),
                };
                let theirs = Side {
                    cards: &|fx| fx.demander().score_pile().ages(lowest..=lowest),
                    count: 1,
                    to: fx.me().to_score(),
                };
                fx.exchange(mine, theirs)?;
                Ok(())
            }),
            Normal(|fx| {
                fx.must(Junk, fx.available().ages(3..=4))?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 30,
        name: "Compass",
        age: 3,
        color: Green,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Health)],
        featured: Prosperity,
        effects: &[Demand(|fx| {
            let to = Transfer(fx.demander().to_board());
            let mine = fx.me().top_cards().with(Health);
            fx.must(to, mine.filter(|c| c.color != Green))?;
            let theirs = fx.demander().top_cards();
            fx.must(Meld, theirs.filter(|c| !c.has(Health)))?;
            Ok(())
        })],
    },
    CardDef {
        number: 31,
        name: "Paper",
        age: 3,
        color: Green,
        icons: [None, Some(Concept), Some(Concept), Some(Prosperity)],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                fx.may_splay(&[Green, Blue], Splay::Left)?;
                Ok(())
            }),
            Normal(|fx| {
                if fx.must(Score, fx.me().top_cards().with(Health))?.is_some() {
                    let me = fx.me();
                    let splayed = me.splayed_colors().into_iter();
                    let left = splayed.filter(|&c| me.splay(c) == Some(Splay::Left));
                    for _ in 0..left.count() {
                        fx.draw(4)?;
                    }
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 32,
        name: "Alchemy",
        age: 3,
        color: Blue,
        icons: [None, Some(Health), Some(Authority), Some(Authority)],
        featured: Authority,
        effects: &[
            Normal(|fx| {
                let mut red = false;
                for _ in fx.me().colors_with(Authority) {
                    let card = fx.draw_and(Reveal, 4)?;
                    red |= fx.def(card)?.color == Red;
                }
                if red {
                    fx.all(Return, |fx| fx.hand())?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.must(Meld, fx.hand())?;
                fx.must(Score, fx.hand())?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 33,
        name: "Translation",
        age: 3,
        color: Blue,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Prosperity)],
        featured: Prosperity,
        effects: &[
            Normal(|fx| {
                fx.may_all(Meld, |fx| fx.me().score_pile())?;
                Ok(())
            }),
            Normal(|fx| {
                let tops = fx.me().top_cards();
                if tops.filter(|c| !c.has(Prosperity)).is_empty() {
                    fx.claim(World)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 34,
        name: "Education",
        age: 3,
        color: Purple,
        icons: [Some(Concept), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Normal(|fx| {
            let highest = fx.me().score_pile().highest();
            if fx.may(Return, highest)?.is_some() {
                let remaining = fx.me().score_pile().highest_value();
                fx.draw(remaining + 2)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 35,
        name: "Feudalism",
        age: 3,
        color: Purple,
        icons: [None, Some(Authority), Some(Health), Some(Authority)],
        featured: Authority,
        effects: &[
            Demand(|fx| {
                let to = Transfer(fx.demander().to_hand());
                if fx.must(to, fx.hand().with(Authority))?.is_some() {
                    for special in Special::ALL {
                        if fx.special(special) == SpecialPlace::Available {
                            fx.move_special(special, SpecialPlace::Junked)?;
                        }
                    }
                }
                Ok(())
            }),
            Normal(|fx| {
                if fx.may_splay(&[Yellow, Purple], Splay::Left)?.is_some() {
                    fx.draw(3)?;
                }
                Ok(())
            }),
        ],
    },
];
