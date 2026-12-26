//! Base set, age 1.

use super::prelude::*;

pub static CARDS: [CardDef; 15] = [
    CardDef {
        number: 1,
        name: "Archery",
        age: 1,
        color: Red,
        icons: [Some(Authority), Some(Concept), None, Some(Authority)],
        featured: Authority,
        effects: &[
            Demand(|fx| {
                fx.draw(1)?;
                fx.must(Transfer(fx.demander().to_hand()), fx.hand().highest())?;
                Ok(())
            }),
            Normal(|fx| {
                fx.must(Junk, fx.available().ages(1..=2))?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 2,
        name: "Metalworking",
        age: 1,
        color: Red,
        icons: [Some(Authority), Some(Authority), None, Some(Authority)],
        featured: Authority,
        effects: &[Normal(|fx| {
            loop {
                let card = fx.draw_and(Reveal, 1)?;
                if !fx.def(card)?.has(Authority) {
                    return Ok(());
                }
                fx.put(Score, card)?;
            }
        })],
    },
    CardDef {
        number: 3,
        name: "Oars",
        age: 1,
        color: Red,
        icons: [Some(Authority), Some(Prosperity), None, Some(Authority)],
        featured: Authority,
        effects: &[
            Demand(|fx| {
                let to = Transfer(fx.demander().to_score());
                while fx.must(to, fx.hand().with(Prosperity))?.is_some() {
                    fx.draw(1)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                if !fx.transferred_by_demand() {
                    fx.draw(1)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 4,
        name: "Agriculture",
        age: 1,
        color: Yellow,
        icons: [None, Some(Health), Some(Health), Some(Health)],
        featured: Health,
        effects: &[Normal(|fx| {
            if let Some(card) = fx.may(Return, fx.hand())? {
                fx.draw_and(Score, card.age() + 1)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 5,
        name: "Domestication",
        age: 1,
        color: Yellow,
        icons: [Some(Authority), Some(Prosperity), None, Some(Authority)],
        featured: Authority,
        effects: &[Normal(|fx| {
            fx.must(Meld, fx.hand().lowest())?;
            fx.draw(1)?;
            Ok(())
        })],
    },
    CardDef {
        number: 6,
        name: "Masonry",
        age: 1,
        color: Yellow,
        icons: [Some(Authority), None, Some(Authority), Some(Authority)],
        featured: Authority,
        effects: &[
            Normal(|fx| {
                fx.may_any_number(Meld, |fx| fx.hand().with(Authority))?;
                Ok(())
            }),
            Normal(|fx| {
                if fx.me().pile_len(Red) == 3 {
                    fx.claim(Monument)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 7,
        name: "Clothing",
        age: 1,
        color: Green,
        icons: [None, Some(Prosperity), Some(Health), Some(Health)],
        featured: Health,
        effects: &[
            Normal(|fx| {
                let colors = fx.me().colors();
                fx.must(Meld, fx.hand().filter(|c| !colors.contains(&c.color)))?;
                Ok(())
            }),
            Normal(|fx| {
                let theirs: Vec<_> = fx.opponents().flat_map(|p| p.colors()).collect();
                let mine = fx.me().colors();
                for _ in mine.iter().filter(|c| !theirs.contains(c)) {
                    fx.draw_and(Score, 1)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 8,
        name: "Sailing",
        age: 1,
        color: Green,
        icons: [Some(Prosperity), Some(Prosperity), None, Some(Health)],
        featured: Prosperity,
        effects: &[Normal(|fx| {
            fx.draw_and(Meld, 1)?;
            Ok(())
        })],
    },
    CardDef {
        number: 9,
        name: "The Wheel",
        age: 1,
        color: Green,
        icons: [None, Some(Authority), Some(Authority), Some(Authority)],
        featured: Authority,
        effects: &[Normal(|fx| {
            fx.draw(1)?;
            fx.draw(1)?;
            Ok(())
        })],
    },
    CardDef {
        number: 10,
        name: "Pottery",
        age: 1,
        color: Blue,
        icons: [None, Some(Health), Some(Health), Some(Health)],
        featured: Health,
        effects: &[
            Normal(|fx| {
                let returned = fx.may_up_to(3, Return, |fx| fx.hand())?;
                if !returned.is_empty() {
                    fx.draw_and(Score, returned.len() as u8)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                fx.draw(1)?;
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 11,
        name: "Tools",
        age: 1,
        color: Blue,
        icons: [None, Some(Concept), Some(Concept), Some(Authority)],
        featured: Concept,
        effects: &[
            Normal(|fx| {
                if fx.may_exactly(3, Return, |fx| fx.hand())?.len() == 3 {
                    fx.draw_and(Meld, 3)?;
                }
                Ok(())
            }),
            Normal(|fx| {
                if fx.may(Return, fx.hand().ages(3..=3))?.is_some() {
                    for _ in 0..3 {
                        fx.draw(1)?;
                    }
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 12,
        name: "Writing",
        age: 1,
        color: Blue,
        icons: [None, Some(Concept), Some(Concept), Some(Prosperity)],
        featured: Concept,
        effects: &[Normal(|fx| {
            fx.draw(2)?;
            Ok(())
        })],
    },
    CardDef {
        number: 13,
        name: "City States",
        age: 1,
        color: Purple,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Authority)],
        featured: Prosperity,
        effects: &[Demand(|fx| {
            if fx.me().icons(Authority) >= 4 {
                let to = Transfer(fx.demander().to_board());
                if fx.must(to, fx.me().top_cards().with(Authority))?.is_some() {
                    fx.draw(1)?;
                }
            }
            Ok(())
        })],
    },
    CardDef {
        number: 14,
        name: "Code of Laws",
        age: 1,
        color: Purple,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Health)],
        featured: Prosperity,
        effects: &[Normal(|fx| {
            let colors = fx.me().colors();
            if let Some(card) = fx.may(Tuck, fx.hand().filter(|c| colors.contains(&c.color)))? {
                fx.may_splay(&[fx.def(card)?.color], Splay::Left)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 15,
        name: "Mysticism",
        age: 1,
        color: Purple,
        icons: [None, Some(Authority), Some(Authority), Some(Authority)],
        featured: Authority,
        effects: &[Normal(|fx| {
            let card = fx.draw_and(Reveal, 1)?;
            if fx.me().colors().contains(&fx.def(card)?.color) {
                fx.put(Meld, card)?;
                fx.draw(1)?;
            }
            Ok(())
        })],
    },
];
