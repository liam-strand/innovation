//! Base set, age 11.

use super::prelude::*;

pub static CARDS: [CardDef; 10] = [
    CardDef {
        number: 106,
        name: "Astrogeology",
        age: 11,
        color: Red,
        icons: [Some(Prosperity), None, Some(Industry), Some(Industry)],
        featured: Industry,
        effects: &[
            Normal(|fx| {
                let card = fx.draw_and(Reveal, 11)?;
                let color = fx.def(card)?.color;
                if fx.splay(color, Splay::Aslant)? {
                    let to = Transfer(fx.me().to_hand());
                    fx.all(to, |fx| fx.me().pile(color).after_first(4))?;
                }
                Ok(())
            }),
            Normal(|fx| {
                if fx.hand().count() >= 8 {
                    fx.win(fx.me().player())?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 107,
        name: "Fusion",
        age: 11,
        color: Red,
        icons: [Some(Efficiency), Some(Efficiency), Some(Efficiency), None],
        featured: Efficiency,
        effects: &[Normal(|fx| {
            let mut value = 11;
            while fx
                .must(Score, fx.me().top_cards().ages(value..=value))?
                .is_some()
            {
                // There are no values below 1.
                let lower = value.saturating_sub(2).max(1)..value;
                if lower.is_empty() {
                    break;
                }
                value = fx.choose_value(lower)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 108,
        name: "Near-Field Comm",
        age: 11,
        color: Yellow,
        icons: [None, Some(Prosperity), Some(Avatar), Some(Avatar)],
        featured: Avatar,
        effects: &[
            Demand(|fx| {
                let value = fx.as_demander(|fx| fx.choose_value(1..=11))?;
                let to = Transfer(fx.demander().to_score());
                fx.all(to, |fx| fx.me().score_pile().ages(value..=value))?;
                Ok(())
            }),
            Normal(|fx| {
                if let Some(card) = fx.must(Reveal, fx.me().score_pile().highest())? {
                    fx.put(SelfExecute, card)?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 109,
        name: "Reclamation",
        age: 11,
        color: Yellow,
        icons: [Some(Prosperity), Some(Health), None, Some(Health)],
        featured: Health,
        effects: &[Normal(|fx| {
            let mut color = Red;
            loop {
                let above = fx.me().pile_len(color).saturating_sub(3);
                let bottom = fx.me().pile(color).after_first(above).cards();
                let returned = fx.all(Return, |fx| fx.these(&bottom))?;
                let sum: u8 = returned.iter().map(|c| c.age()).sum();
                let melded = fx.draw_and(Meld, sum.div_ceil(2))?;
                if returned.len() < 3 {
                    return Ok(());
                }
                color = fx.def(melded)?.color;
            }
        })],
    },
    CardDef {
        number: 110,
        name: "Hypersonics",
        age: 11,
        color: Green,
        icons: [Some(Industry), Some(Industry), Some(Concept), None],
        featured: Industry,
        effects: &[Demand(|fx| {
            // Cards uncovered on the way don't count. Top cards all differ in color.
            let tops = fx.me().top_cards().cards();
            let shares_value = |c: &Card| tops.iter().any(|o| o != c && o.age() == c.age());
            let paired: Vec<_> = tops.iter().copied().filter(shares_value).collect();
            if let Some(first) = fx.must(Return, fx.these(&paired))? {
                let value = first.age();
                let second = fx.these(&paired).ages(value..=value).except(&[first]);
                fx.must(Return, second)?;
                fx.all(Return, |fx| {
                    let score = fx.me().score_pile().ages(1..=value);
                    fx.hand().ages(1..=value).and(score)
                })?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 111,
        name: "Space Traffic",
        age: 11,
        color: Green,
        icons: [Some(Prosperity), Some(Prosperity), Some(Efficiency), None],
        featured: Prosperity,
        effects: &[Normal(|fx| {
            loop {
                let card = fx.draw(11)?;
                let color = fx.def(card)?.color;
                let above = fx.me().bottom(color);
                fx.put(Tuck, card)?;
                if above.is_some_and(|c| c.age() == 11) {
                    return fx.lose();
                }
                fx.all(Score, |fx| fx.me().pile(color).after_first(5))?;
                fx.splay(color, Splay::Aslant)?;
                let mine = fx.me().points();
                if fx.opponents().all(|p| p.points() <= mine) {
                    return Ok(());
                }
            }
        })],
    },
    CardDef {
        number: 112,
        name: "Climatology",
        age: 11,
        color: Blue,
        icons: [Some(Health), None, Some(Health), Some(Health)],
        featured: Health,
        effects: &[
            Demand(|fx| {
                let others = Icon::ALL.into_iter().filter(|&i| i != Health);
                let others: Vec<_> = others.collect();
                let icon = fx.as_demander(|fx| fx.choose_icon(&others))?;
                // Cards uncovered on the way don't count.
                let tops = fx.me().top_cards().cards();
                fx.must_several(2, Return, |fx| fx.these(&tops).with(icon))?;
                Ok(())
            }),
            Normal(|fx| {
                if let Some(card) = fx.must(Return, fx.me().top_cards())? {
                    fx.all(Return, |fx| fx.me().score_pile().ages(card.age()..=11))?;
                }
                Ok(())
            }),
        ],
    },
    CardDef {
        number: 113,
        name: "Solar Sailing",
        age: 11,
        color: Blue,
        icons: [Some(Efficiency), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Normal(|fx| {
            let card = fx.draw_and(Meld, 11)?;
            let color = fx.def(card)?.color;
            if fx.me().splay(color) != Some(Splay::Aslant) {
                fx.all(Return, |fx| fx.me().pile(color).after_first(4))?;
                fx.splay(color, Splay::Aslant)?;
            }
            if fx.me().pile_len(color) >= 6 {
                fx.win(fx.me().player())?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 114,
        name: "Escapism",
        age: 11,
        color: Purple,
        icons: [Some(Avatar), None, Some(Avatar), Some(Avatar)],
        featured: Avatar,
        effects: &[Normal(|fx| {
            let junked = fx.must(Reveal, fx.hand())?;
            if let Some(card) = junked {
                fx.put(Junk, card)?;
            }
            // Without a card to junk, the value is 0, which draws 1s.
            let value = junked.map_or(0, Card::age);
            fx.all(Return, |fx| fx.hand().ages(value..=value))?;
            for _ in 0..3 {
                fx.draw(value)?;
            }
            if let Some(card) = junked {
                fx.put(SelfExecute, card)?;
            }
            Ok(())
        })],
    },
    CardDef {
        number: 115,
        name: "Whataboutism",
        age: 11,
        color: Purple,
        icons: [Some(Concept), None, Some(Avatar), Some(Concept)],
        featured: Concept,
        effects: &[Demand(|fx| {
            // Cards uncovered on the way don't count.
            let demands = fx.me().top_cards().filter(|c| c.has_demand()).cards();
            let to = Transfer(fx.demander().to_board());
            if !fx.all(to, |fx| fx.these(&demands))?.is_empty() {
                let (mine, theirs) = (fx.me().to_score(), fx.demander().to_score());
                fx.exchange(
                    Side {
                        cards: &|fx| fx.me().score_pile(),
                        count: ALL,
                        to: theirs,
                    },
                    Side {
                        cards: &|fx| fx.demander().score_pile(),
                        count: ALL,
                        to: mine,
                    },
                )?;
            }
            Ok(())
        })],
    },
];
