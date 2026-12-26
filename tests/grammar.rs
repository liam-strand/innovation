//! Checks the parser against `innovation-notation.ebnf` itself.
//!
//! The grammar file is read and interpreted here, so the two can't drift apart.

use innovation::notation::parse;
use innovation::rng::Rng;
use std::collections::{BTreeSet, HashMap};

const GRAMMAR: &str = include_str!("../innovation-notation.ebnf");

// ---- A small EBNF interpreter ----

enum Node {
    Rule(String),
    Literal(String),
    Class {
        negated: bool,
        ranges: Vec<(char, char)>,
    },
    Sequence(Vec<usize>),
    Either(Vec<usize>),
    Repeat {
        node: usize,
        min: usize,
        many: bool,
    },
}

struct Grammar {
    nodes: Vec<Node>,
    rules: HashMap<String, usize>,
}

impl Grammar {
    fn read(text: &str) -> Grammar {
        let mut source = String::new();
        let mut rest = text;
        while let Some(start) = rest.find("/*") {
            source.push_str(&rest[..start]);
            rest = &rest[start + rest[start..].find("*/").expect("closed comment") + 2..];
        }
        source.push_str(rest);
        let mut reader = Reader {
            chars: source.chars().collect(),
            at: 0,
            grammar: Grammar {
                nodes: Vec::new(),
                rules: HashMap::new(),
            },
        };
        while let Some(name) = reader.rule_start() {
            let body = reader.either();
            assert!(
                reader.grammar.rules.insert(name.clone(), body).is_none(),
                "{name} twice"
            );
        }
        assert_eq!(reader.at, reader.chars.len(), "unread grammar");
        reader.grammar
    }

    fn accepts(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        let mut memo = HashMap::new();
        self.ends(self.rules["document"], 0, &chars, &mut memo)
            .contains(&chars.len())
    }

    /// Everywhere that a match starting at `at` can end.
    fn ends(
        &self,
        node: usize,
        at: usize,
        text: &[char],
        memo: &mut HashMap<(usize, usize), BTreeSet<usize>>,
    ) -> BTreeSet<usize> {
        if let Some(known) = memo.get(&(node, at)) {
            return known.clone();
        }
        let ends = match &self.nodes[node] {
            Node::Rule(name) => {
                let body = *self
                    .rules
                    .get(name)
                    .unwrap_or_else(|| panic!("no rule {name}"));
                self.ends(body, at, text, memo)
            }
            Node::Literal(s) => {
                let s: Vec<char> = s.chars().collect();
                text[at..]
                    .starts_with(&s)
                    .then_some(at + s.len())
                    .into_iter()
                    .collect()
            }
            Node::Class { negated, ranges } => {
                let matches = |c: &char| ranges.iter().any(|(a, b)| a <= c && c <= b) != *negated;
                text.get(at)
                    .filter(|c| matches(c))
                    .map(|_| at + 1)
                    .into_iter()
                    .collect()
            }
            Node::Sequence(parts) => {
                let mut ends = BTreeSet::from([at]);
                for &part in parts {
                    ends = ends
                        .iter()
                        .flat_map(|&e| self.ends(part, e, text, memo))
                        .collect();
                }
                ends
            }
            Node::Either(options) => options
                .iter()
                .flat_map(|&o| self.ends(o, at, text, memo))
                .collect(),
            Node::Repeat { node, min, many } => {
                let mut all = BTreeSet::new();
                if *min == 0 {
                    all.insert(at);
                }
                let mut new = vec![at];
                while let Some(from) = new.pop() {
                    for end in self.ends(*node, from, text, memo) {
                        if all.insert(end) && *many {
                            new.push(end);
                        }
                    }
                }
                all
            }
        };
        memo.insert((node, at), ends.clone());
        ends
    }
}

struct Reader {
    chars: Vec<char>,
    at: usize,
    grammar: Grammar,
}

impl Reader {
    fn space(&mut self) {
        while self.chars.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1;
        }
    }

    fn peek(&mut self) -> char {
        self.space();
        self.chars.get(self.at).copied().unwrap_or('\0')
    }

    fn name(&mut self) -> String {
        self.space();
        let is_name = |c: &&char| c.is_alphanumeric() || **c == '_';
        let name: String = self.chars[self.at..].iter().take_while(is_name).collect();
        self.at += name.len();
        name
    }

    fn rule_start(&mut self) -> Option<String> {
        let start = self.at;
        let name = self.name();
        self.space();
        if !name.is_empty() && self.chars[self.at..].starts_with(&[':', ':', '=']) {
            self.at += 3;
            return Some(name);
        }
        self.at = start;
        None
    }

    fn add(&mut self, node: Node) -> usize {
        self.grammar.nodes.push(node);
        self.grammar.nodes.len() - 1
    }

    fn either(&mut self) -> usize {
        let mut options = vec![self.sequence()];
        while self.peek() == '|' {
            self.at += 1;
            options.push(self.sequence());
        }
        self.add(Node::Either(options))
    }

    fn sequence(&mut self) -> usize {
        let mut parts = Vec::new();
        loop {
            let c = self.peek();
            let node = match c {
                '\'' | '"' => {
                    let end = self.at + 1 + self.until(|x| x == c);
                    let literal = self.chars[self.at + 1..end].iter().collect();
                    self.at = end + 1;
                    self.add(Node::Literal(literal))
                }
                '[' => self.class(),
                '(' => {
                    self.at += 1;
                    let inner = self.either();
                    assert_eq!(self.peek(), ')');
                    self.at += 1;
                    inner
                }
                c if c.is_alphabetic() => {
                    if let Some(_next_rule) = {
                        let at = self.at;
                        let next = self.rule_start();
                        self.at = at;
                        next
                    } {
                        break;
                    }
                    let name = self.name();
                    self.add(Node::Rule(name))
                }
                _ => break,
            };
            let repeat = match self.chars.get(self.at) {
                Some('?') => Some((0, false)),
                Some('*') => Some((0, true)),
                Some('+') => Some((1, true)),
                _ => None,
            };
            parts.push(match repeat {
                Some((min, many)) => {
                    self.at += 1;
                    self.add(Node::Repeat { node, min, many })
                }
                None => node,
            });
        }
        self.add(Node::Sequence(parts))
    }

    /// How many characters after the current one come before the first match.
    fn until(&self, test: impl Fn(char) -> bool) -> usize {
        self.chars[self.at + 1..]
            .iter()
            .position(|&c| test(c))
            .expect("closed")
    }

    fn class(&mut self) -> usize {
        let end = self.at + 1 + self.until(|c| c == ']');
        let mut inside: Vec<char> = Vec::new();
        let mut escaped = false;
        for &c in &self.chars[self.at + 1..end] {
            match (escaped, c) {
                (false, '\\') => escaped = true,
                (true, c) => {
                    inside.push(match c {
                        't' => '\t',
                        'r' => '\r',
                        'n' => '\n',
                        other => panic!("\\{other}"),
                    });
                    escaped = false;
                }
                (false, c) => inside.push(c),
            }
        }
        self.at = end + 1;
        let negated = inside[0] == '^' && inside.len() > 1;
        if negated {
            inside.remove(0);
        }
        let mut ranges = Vec::new();
        let mut i = 0;
        while i < inside.len() {
            let is_range = i + 2 < inside.len() && inside[i + 1] == '-';
            let last = if is_range { i + 2 } else { i };
            ranges.push((inside[i], inside[last]));
            i = last + 1;
        }
        self.add(Node::Class { negated, ranges })
    }
}

// ---- Samples ----

const GOOD: &[&str] = &[
    "1.p1 d11",
    "1.p1 d0",
    "1.p1 d 10=E101",
    "1.p10 d1",
    "1.p1 m A018@museum",
    "1.p1 +x A018 1:p1{d3} | d1 | d1",
    "1.p1 +{r A018,A020}|d1",
    "1.p1 +x A018 {r A018} | d1",
    "1.p1 x B047 (y 2; e C033 3; h) 1:!p2{> 3,4 p1.score} 1:!p2{} 2:p1{s B020}",
    "1.p1 x B047 (h; {d2; s 2})",
    "1.p1 i *Expansion {kP^}",
    "1.p1 m B003 {u 4=A018}",
    "1.p1 m B003 {z A077; p2{s F001}}",
    "1.p1 x B003 p3{y 2; d2} !p4{y 1} +p1{d1}",
    "1.p1 x B001 !p2{p1{c 3}; > 3,3 p1.hand}",
    "1.p1 x B001 p1{x B002 1:p1{x B003 p1{d1}}; -}",
    "1.p1 x B001 p1{w 3,4 <> 1@p2.score; w<>2; w 1<>}",
    "1.p1 x B001 p1{cB; c B003; c p2; c :industry; c 12; c yes; c R,Y; c set B}",
    "1.p1 x B001 p1{kB_; kR/; kY<; k P^; kp2.G_}",
    "1.p1 x B001 p1{j 1@available; j deck 3; j B001; j *Empire; n win; n lose}",
    "1.p1 a 3@safe:2 {p2{d F4}; p3{d F2=F020}}",
    "1.p1 x B001 p1{a *World; a B004@board; f 4; g U3; v B001,B002; o E014; ~fade(F001); ~swap}",
    "1.p1 m B003 {o E014 (h) e:p2{d1} 1:p1{}}",
    "1.p1 d {s 2}",
    "1.p1 d1\n# draw",
    "1.p1 d1 # p1,p3 (score)",
    "1.p1 d1\np2 concedes\n1.p3 d1\n# p3 (elimination)",
    "1.p1 d1 % note: m B003\n1.p2 d1 %x\n",
    "0. p1 m B003 (B010), p2 m B007\n1.p2 d1",
    "[Position \"5.p2/1 p1 []\"]\n5.p2 d1",
    "5.p5 p1 [] p2 []",
    "5.p2/1 p1 [R:B004 B>:B014,B003] hand(1,B020) score(3,3)\n p2 [Y^:B018,B009] achievements(1,*World)\n shared available(2,3,4) junk ( ? )",
    " \n1. p1 d1\n",
    "1.p1 x B001 p1{ }",
    "1.p1 d1 { }",
    "1.p1 x B001 p1{\n d1 ;\n d2 }",
    "5.p2 p1 [ ]",
    "1.p1 x B001 p1{~a( )}",
];

const BAD: &[&str] = &[
    "",
    "1.p1 d11.p2 d1",
    "1.p1 d12",
    "1.p11 d1",
    "1.p0 d1",
    "0.p1 d1",
    "1.p1 m 3",
    "1.p1 m B03",
    "1.p1 d1 |",
    "1.p1 x B001 p1{d1;}",
    "1.p1 x B001 p1{d1",
    "1.p1 kG>",
    "1.p1 e B018",
    "1.p1 h",
    "1.p1 x B001 ()",
    "1.p1 m B001,B002",
    "1.p1 d1 #",
    "1.p1 x B001 p1{> B005}",
    "1.p1 x B001 p1{kB}",
    "1.p1 x B001 p1{cA}",
    "1.p1 x B001 {e C001 3}",
    "p1 []",
    "1.p1 i War",
    "1.p1 d",
    "1.p1 n win",
    "1.p1 x B001 p1{kp2 R_}",
    "1.p1 p2{d1}",
    "1.p1 d1 % unfinished comment",
];

#[test]
fn samples_are_judged_correctly() {
    let grammar = Grammar::read(GRAMMAR);
    for text in GOOD {
        assert!(grammar.accepts(text), "grammar rejects {text:?}");
        let tree = parse(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
        let printed = tree.to_string();
        let again = parse(&printed).unwrap_or_else(|e| panic!("{printed:?}: {e}"));
        assert_eq!(tree, again, "{text:?} printed as {printed:?}");
    }
    for text in BAD {
        assert!(!grammar.accepts(text), "grammar accepts {text:?}");
        assert!(parse(text).is_err(), "parser accepts {text:?}");
    }
}

#[test]
fn parser_and_grammar_agree_on_mangled_samples() {
    let grammar = Grammar::read(GRAMMAR);
    let mut rng = Rng::new(1);
    let snippets: Vec<char> = " ;,|{}()[]<>=:.@!+-_~*%#?/^\n\"0123456789pexdmsrkBRYE"
        .chars()
        .collect();
    let (mut accepted, mut rejected) = (0, 0);
    for round in 0..400 {
        for sample in GOOD {
            let mut text: Vec<char> = sample.chars().collect();
            for _ in 0..1 + round % 3 {
                let at = rng.below(text.len());
                match rng.below(4) {
                    0 => drop(text.remove(at)),
                    1 => text.insert(at, snippets[rng.below(snippets.len())]),
                    2 => text[at] = snippets[rng.below(snippets.len())],
                    _ => {
                        let other = rng.below(text.len());
                        text.swap(at, other);
                    }
                }
                if text.is_empty() {
                    break;
                }
            }
            let text: String = text.into_iter().collect();
            let expected = grammar.accepts(&text);
            let actual = parse(&text);
            assert_eq!(expected, actual.is_ok(), "{text:?}: {actual:?}");
            match expected {
                true => accepted += 1,
                false => rejected += 1,
            }
        }
    }
    // Make sure the test exercises both sides.
    assert!(
        accepted > 500 && rejected > 500,
        "{accepted} accepted, {rejected} rejected"
    );
}
