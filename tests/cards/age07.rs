use crate::check;

#[test]
fn b066_combustion() {
    // Red and green show prosperity on p1's board: two cards, p2's choice.
    check(
        "5.p1 p1 [R:B066,B001 G:B008] p2 [] score(B012,B016,B026)",
        "5.p1 x B066 1:!p2{> B016,B012 p1.score} 2:p1{r B001}",
        "5.p1/1 p1 [R:B066 G:B008] score(B012,B016) p2 [] score(B026)",
    );
    // As much as possible with only one card to give.
    check(
        "5.p1 p1 [R:B066,B001 G:B008] p2 [] score(B026)",
        "5.p1 x B066 1:!p2{> B026 p1.score} 2:p1{r B001}",
        "5.p1/1 p1 [R:B066 G:B008] score(B026) p2 []",
    );
    // Colors count, not icons. Combustion is its own bottom red card.
    check(
        "5.p1 p1 [R:B066] p2 [] score(B012,B016)",
        "5.p1 x B066 1:!p2{> B016 p1.score} 2:p1{r B066}",
        "5.p1/1 p1 [] score(B016) p2 [] score(B012)",
    );
    // p2 has enough prosperity to share instead of being subject to the demand.
    check(
        "5.p1 p1 [R:B066] p2 [R:B027] score(B012)",
        "5.p1 x B066 2:p2{r B027} 2:p1{r B066} +p1{d1=B005}",
        "5.p1/1 p1 [] hand(B005) p2 [] score(B012)",
    );
}

#[test]
fn b067_explosives() {
    check(
        "5.p1 p1 [R:B067] p2 [] hand(B001,B016,B026,B036,B046)",
        "5.p1 x B067 1:!p2{> B046,B036,B026 p1.hand}",
        "5.p1/1 p1 [R:B067] hand(B026,B036,B046) p2 [] hand(B001,B016)",
    );
    // p2 picks among tied cards.
    check(
        "5.p1 p1 [R:B067] p2 [] hand(B026,B027,B028,B029)",
        "5.p1 x B067 1:!p2{> B028,B026,B029 p1.hand}",
        "5.p1/1 p1 [R:B067] hand(B026,B028,B029) p2 [] hand(B027)",
    );
    // Left without a hand: draw a 7.
    check(
        "5.p1 p1 [R:B067] p2 [] hand(B001,B016)",
        "5.p1 x B067 1:!p2{> B016,B001 p1.hand; d7=B068}",
        "5.p1/1 p1 [R:B067] hand(B001,B016) p2 [] hand(B068)",
    );
    // Nothing transferred, so no draw.
    check(
        "5.p1 p1 [R:B067] p2 []",
        "5.p1 x B067",
        "5.p1/1 p1 [R:B067] p2 []",
    );
}

#[test]
fn b068_refrigeration() {
    check(
        "5.p1 p1 [Y:B068] hand(B012) p2 [] hand(B001,B016,B026)",
        "5.p1 x B068 1:!p2{r B026,B001} 2:p1{s B012}",
        "5.p1/1 p1 [Y:B068] score(B012) p2 [] hand(B016)",
    );
    // One card is kept, and scoring is optional.
    check(
        "5.p1 p1 [Y:B068] hand(B012) p2 [] hand(B016)",
        "5.p1 x B068 2:p1{-}",
        "5.p1/1 p1 [Y:B068] hand(B012) p2 [] hand(B016)",
    );
    // p2 shares the second effect and escapes the demand.
    check(
        "5.p1 p1 [Y:B068] p2 [Y:B004] hand(B001,B016)",
        "5.p1 x B068 2:p2{s B001} +p1{d7=B066}",
        "5.p1/1 p1 [Y:B068] hand(B066) p2 [Y:B004] hand(B016) score(B001)",
    );
}

#[test]
fn b069_sanitation() {
    let junk8 = "shared junk(8,8,8,8,8,8,8,8,8,8)";
    check(
        "5.p1 p1 [Y:B069] hand(B012,B016) p2 [] hand(B001,B026,B036)",
        "5.p1 x B069 1:!p2{w B036,B026 <> B012} 2:p1{c 8; j deck 8}",
        &format!("5.p1/1 p1 [Y:B069] hand(B016,B026,B036) p2 [] hand(B001,B012) {junk8}"),
    );
    // Ties on both sides. Nine 7s are left in their deck.
    check(
        "5.p1 p1 [Y:B069] hand(B011,B012) p2 [] hand(B016,B017,B026)",
        "5.p1 x B069 1:!p2{w B026,B017 <> B011} 2:p1{c 7; j deck 7}",
        "5.p1/1 p1 [Y:B069] hand(B012,B017,B026) p2 [] hand(B011,B016) \
         shared junk(7,7,7,7,7,7,7,7,7)",
    );
    // p2's card is lower than p1's lowest, but doesn't come back.
    check(
        "5.p1 p1 [Y:B069] hand(B026) p2 [] hand(B001)",
        "5.p1 x B069 1:!p2{w B001 <> B026} 2:p1{c 8; j deck 8}",
        &format!("5.p1/1 p1 [Y:B069] hand(B001) p2 [] hand(B026) {junk8}"),
    );
    // Either side may be empty.
    check(
        "5.p1 p1 [Y:B069] p2 [] hand(B026,B036)",
        "5.p1 x B069 1:!p2{w B036,B026 <>} 2:p1{c 8; j deck 8}",
        &format!("5.p1/1 p1 [Y:B069] hand(B026,B036) p2 [] {junk8}"),
    );
    check(
        "5.p1 p1 [Y:B069] hand(B012,B026) p2 []",
        "5.p1 x B069 1:!p2{w <> B012} 2:p1{c 8; j deck 8}",
        &format!("5.p1/1 p1 [Y:B069] hand(B026) p2 [] hand(B012) {junk8}"),
    );
}

#[test]
fn b070_bicycle() {
    check(
        "5.p1 p1 [G:B070] hand(B001,B026) score(B016) p2 []",
        "5.p1 x B070 1:p1{c yes; w B001,B026 <> B016}",
        "5.p1/1 p1 [G:B070] hand(B016) score(B001,B026) p2 []",
    );
    check(
        "5.p1 p1 [G:B070] score(B016,B026) p2 []",
        "5.p1 x B070 1:p1{c yes; w <> B016,B026}",
        "5.p1/1 p1 [G:B070] hand(B016,B026) p2 []",
    );
    check(
        "5.p1 p1 [G:B070] hand(B001) score(B016) p2 []",
        "5.p1 x B070 1:p1{-}",
        "5.p1/1 p1 [G:B070] hand(B001) score(B016) p2 []",
    );
    check(
        "5.p1 p1 [G:B070] p2 []",
        "5.p1 x B070",
        "5.p1/1 p1 [G:B070] p2 []",
    );
}

#[test]
fn b071_electricity() {
    // Emancipation has industry. Construction is only uncovered, so it stays.
    check(
        "5.p1 p1 [R:B001,B016 Y:B004 G:B071 P:B065] p2 []",
        "5.p1 x B071 1:p1{r B004,B001; d8=B076; d8=B078}",
        "5.p1/1 p1 [R:B016 G:B071 P:B065] hand(B076,B078) p2 []",
    );
    check(
        "5.p1 p1 [G:B071] p2 []",
        "5.p1 x B071",
        "5.p1/1 p1 [G:B071] p2 []",
    );
    // p2 shares, so p1 gets the free draw.
    check(
        "5.p1 p1 [G:B071] p2 [R:B067 B:B012]",
        "5.p1 x B071 1:p2{r B012; d8=B076} +p1{d7=B066}",
        "5.p1/1 p1 [G:B071] hand(B066) p2 [R:B067] hand(B076)",
    );
}

#[test]
fn b072_evolution() {
    check(
        "5.p1 p1 [B:B072] score(B026) p2 []",
        "5.p1 x B072 1:p1{c 1; d8=B076; s B076; r B026}",
        "5.p1/1 p1 [B:B072] score(B076) p2 []",
    );
    // The card just scored may be the only one to return.
    check(
        "5.p1 p1 [B:B072] p2 []",
        "5.p1 x B072 1:p1{c 1; d8=B076; s B076; r B076}",
        "5.p1/1 p1 [B:B072] p2 []",
    );
    check(
        "5.p1 p1 [B:B072] score(B016,B026) p2 []",
        "5.p1 x B072 1:p1{c 2; d4=B036}",
        "5.p1/1 p1 [B:B072] hand(B036) score(B016,B026) p2 []",
    );
    // Without a score pile, the highest value is 0.
    check(
        "5.p1 p1 [B:B072] p2 []",
        "5.p1 x B072 1:p1{c 2; d1=B001}",
        "5.p1/1 p1 [B:B072] hand(B001) p2 []",
    );
    check(
        "5.p1 p1 [B:B072] score(B026) p2 []",
        "5.p1 x B072 1:p1{-}",
        "5.p1/1 p1 [B:B072] score(B026) p2 []",
    );
}

#[test]
fn b073_publications() {
    check(
        "5.p1 p1 [B:B073,B012] p2 []",
        "5.p1 x B073 1:p1{kB^} 2:p1{j *World}",
        "5.p1/1 p1 [B^:B073,B012] p2 [] shared junk(*World)",
    );
    check(
        "5.p1 p1 [B:B073] p2 [] shared junk(*World)",
        "5.p1 x B073 2:p1{> *World available}",
        "5.p1/1 p1 [B:B073] p2 []",
    );
}

#[test]
fn b074_lighting() {
    // Three tucked, of two different values.
    check(
        "5.p1 p1 [P:B074] hand(B001,B012,B016,B026) p2 []",
        "5.p1 x B074 1:p1{t B001,B012,B016; d7=B066; s B066; d7=B067; s B067}",
        "5.p1/1 p1 [R:B001,B016 B:B012 P:B074] hand(B026) score(B066,B067) p2 []",
    );
    // Two of the same value count once.
    check(
        "5.p1 p1 [P:B074] hand(B026,B027) p2 []",
        "5.p1 x B074 1:p1{t B026,B027; d7=B066; s B066}",
        "5.p1/1 p1 [R:B026,B027 P:B074] score(B066) p2 []",
    );
    // Stopping after one.
    check(
        "5.p1 p1 [P:B074] hand(B026,B027) p2 []",
        "5.p1 x B074 1:p1{t B026; d7=B066; s B066}",
        "5.p1/1 p1 [R:B026 P:B074] hand(B027) score(B066) p2 []",
    );
    check(
        "5.p1 p1 [P:B074] hand(B026) p2 []",
        "5.p1 x B074 1:p1{-}",
        "5.p1/1 p1 [P:B074] hand(B026) p2 []",
    );
    check(
        "5.p1 p1 [P:B074] p2 []",
        "5.p1 x B074",
        "5.p1/1 p1 [P:B074] p2 []",
    );
}

#[test]
fn b075_railroad() {
    let board = "[R>:B001,B016 Y^:B004,B005 G<:B008,B009 B>:B012,B011 P:B075]";
    // Only red and blue are splayed right.
    check(
        &format!("5.p1 p1 {board} hand(B026,B027) p2 []"),
        "5.p1 x B075 1:p1{r B027,B026} 2:p1{d6=B056; d6=B057; d6=B058} 3:p1{kB^}",
        "5.p1/1 p1 [R>:B001,B016 Y^:B004,B005 G<:B008,B009 B^:B012,B011 P:B075] \
         hand(B056,B057,B058) p2 []",
    );
    check(
        &format!("5.p1 p1 {board} p2 []"),
        "5.p1 x B075 2:p1{d6=B056; d6=B057; d6=B058} 3:p1{-}",
        &format!("5.p1/1 p1 {board} hand(B056,B057,B058) p2 []"),
    );
    // Nothing is splayed right.
    check(
        "5.p1 p1 [P:B075] p2 []",
        "5.p1 x B075 2:p1{d6=B056; d6=B057; d6=B058}",
        "5.p1/1 p1 [P:B075] hand(B056,B057,B058) p2 []",
    );
}
