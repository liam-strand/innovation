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
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 27,
        name: "Optics",
        age: 3,
        color: Red,
        icons: [Some(Prosperity), Some(Prosperity), Some(Prosperity), None],
        featured: Prosperity,
        effects: &[Todo],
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
        effects: &[TodoDemand, Todo],
    },
    CardDef {
        number: 30,
        name: "Compass",
        age: 3,
        color: Green,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Health)],
        featured: Prosperity,
        effects: &[TodoDemand],
    },
    CardDef {
        number: 31,
        name: "Paper",
        age: 3,
        color: Green,
        icons: [None, Some(Concept), Some(Concept), Some(Prosperity)],
        featured: Concept,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 32,
        name: "Alchemy",
        age: 3,
        color: Blue,
        icons: [None, Some(Health), Some(Authority), Some(Authority)],
        featured: Authority,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 33,
        name: "Translation",
        age: 3,
        color: Blue,
        icons: [None, Some(Prosperity), Some(Prosperity), Some(Prosperity)],
        featured: Prosperity,
        effects: &[Todo, Todo],
    },
    CardDef {
        number: 34,
        name: "Education",
        age: 3,
        color: Purple,
        icons: [Some(Concept), Some(Concept), Some(Concept), None],
        featured: Concept,
        effects: &[Todo],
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
