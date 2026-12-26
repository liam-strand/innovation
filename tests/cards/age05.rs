use crate::check;

#[test]
fn b046_coal() {
    // The drawn red card is tucked, red is splayed, and the top two red cards
    // are scored one after the other.
    check(
        "5.p1 p1 [R:B046,B001] p2 []",
        "5.p1 x B046 1:p1{d5=B047; t B047} 2:p1{kR>} 3:p1{c R; s B046; s B001}",
        "5.p1/1 p1 [R:B047] score(B001,B046) p2 []",
    );
    // A single red card can't be splayed, and choosing a color is optional.
    check(
        "5.p1 p1 [R:B046] p2 []",
        "5.p1 x B046 1:p1{d5=B049; t B049} 3:p1{-}",
        "5.p1/1 p1 [R:B046 Y:B049] p2 []",
    );
    // A color with one card only scores that one.
    check(
        "5.p1 p1 [R:B046] p2 []",
        "5.p1 x B046 1:p1{d5=B049; t B049} 3:p1{c Y; s B049}",
        "5.p1/1 p1 [R:B046] score(B049) p2 []",
    );
}

#[test]
fn b047_the_pirate_code() {
    // p2 picks two of the three cards worth 4 or less. Then p1 scores the
    // lowest top card with prosperity.
    check(
        "5.p1 p1 [R:B047 G:B008] p2 [] score(B001,B016,B026,B046)",
        "5.p1 x B047 1:!p2{> B026,B001 p1.score} 2:p1{s B008}",
        "5.p1/1 p1 [R:B047] score(B001,B008,B026) p2 [] score(B016,B046)",
    );
    // Nothing to transfer, so nothing is scored.
    check(
        "5.p1 p1 [R:B047 G:B008] p2 [] score(B046)",
        "5.p1 x B047",
        "5.p1/1 p1 [R:B047 G:B008] p2 [] score(B046)",
    );
    // One card is enough. p3 shares the second effect, though the transfer
    // wasn't from them.
    check(
        "5.p1 p1 [R:B047] p2 [] score(B001) p3 [P:B044]",
        "5.p1 x B047 1:!p2{> B001 p1.score} 2:p3{s B044} 2:p1{s B047} +p1{d1=B004}",
        "5.p1/1 p1 [] hand(B004) score(B001,B047) p2 [] p3 [] score(B044)",
    );
}

#[test]
fn b048_statistics() {
    // p1 picks the value; p2 has to take back all of those cards.
    check(
        "5.p1 p1 [Y:B048,B004] p2 [] hand(B009) score(B001,B002,B016)",
        "5.p1 x B048 1:!p2{p1{c 1}; > B002,B001 hand} 2:p1{kY>}",
        "5.p1/1 p1 [Y>:B048,B004] p2 [] hand(B001,B002,B009) score(B016)",
    );
}

#[test]
fn b049_steam_engine() {
    // The yellow card just tucked is at the bottom.
    check(
        "5.p1 p1 [Y:B049] p2 []",
        "5.p1 x B049 1:p1{d4=B036; t B036; d4=B038; t B038; s B038}",
        "5.p1/1 p1 [R:B036 Y:B049] score(B038) p2 []",
    );
    // Steam Engine scores itself and the age 6 deck is junked.
    check(
        "5.p1 p1 [Y:B049] p2 []",
        "5.p1 x B049 1:p1{d4=B036; t B036; d4=B040; t B040; s B049; j deck 6}",
        "5.p1/1 p1 [R:B036 G:B040] score(B049) p2 [] shared junk(6,6,6,6,6,6,6,6,6,6)",
    );
    // p2 shares and has no yellow card to score.
    check(
        "5.p1 p1 [Y:B049] p2 [R:B036]",
        "5.p1 x B049 1:p2{d4=B040; t B040; d4=B041; t B041} \
         1:p1{d4=B042; t B042; d4=B044; t B044; s B049; j deck 6} +p1{d4=B043}",
        "5.p1/1 p1 [B:B042 P:B044] hand(B043) score(B049) p2 [R:B036 G:B040,B041] \
         shared junk(6,6,6,6,6,6,6,6,6,6)",
    );
}

#[test]
fn b050_banking() {
    // p2 chooses between red and yellow; green doesn't count.
    check(
        "5.p1 p1 [G:B050 P:B044] p2 [R:B046 Y:B049 G:B061]",
        "5.p1 x B050 1:!p2{> B049 p1.board; d5=B047; s B047}",
        "5.p1/1 p1 [Y:B049 G:B050 P:B044] p2 [R:B046 G:B061] score(B047)",
    );
    // Only a green card with industry: nothing moves, nothing is drawn.
    check(
        "5.p1 p1 [G:B050,B008 P:B044] p2 [G:B061]",
        "5.p1 x B050 2:p1{kG>}",
        "5.p1/1 p1 [G>:B050,B008 P:B044] p2 [G:B061]",
    );
    check(
        "5.p1 p1 [G:B050,B008 P:B044] p2 []",
        "5.p1 x B050 2:p1{-}",
        "5.p1/1 p1 [G:B050,B008 P:B044] p2 []",
    );
}

#[test]
fn b051_measurement() {
    // Three red cards: splay them and draw a 3.
    check(
        "5.p1 p1 [R:B001,B002,B003 G:B051] hand(B009) p2 []",
        "5.p1 x B051 1:p1{-}",
        "5.p1/1 p1 [R:B001,B002,B003 G:B051] hand(B009) p2 []",
    );
    check(
        "5.p1 p1 [R:B001,B002,B003 G:B051] hand(B016) p2 []",
        "5.p1 x B051 1:p1{v B016; r B016; kR>; d3=B026}",
        "5.p1/1 p1 [R>:B001,B002,B003 G:B051] hand(B026) p2 []",
    );
    // No red cards: a value of 0 draws a 1.
    check(
        "5.p1 p1 [G:B051] hand(B001) p2 []",
        "5.p1 x B051 1:p1{v B001; r B001; d1=B004}",
        "5.p1/1 p1 [G:B051] hand(B004) p2 []",
    );
    // Nothing to return.
    check(
        "5.p1 p1 [G:B051] p2 []",
        "5.p1 x B051",
        "5.p1/1 p1 [G:B051] p2 []",
    );
}

#[test]
fn b052_chemistry() {
    // The highest top card is a 7, so an 8 is scored. Any scored card may then
    // be returned.
    check(
        "5.p1 p1 [R:B066 B:B052,B010] score(B001) p2 []",
        "5.p1 x B052 1:p1{kB>} 2:p1{d8=B076; s B076; r B001}",
        "5.p1/1 p1 [R:B066 B>:B052,B010] score(B076) p2 []",
    );
    // With nothing else there, the new card goes straight back.
    check(
        "5.p1 p1 [B:B052,B010] p2 []",
        "5.p1 x B052 1:p1{-} 2:p1{d6=B056; s B056; r B056}",
        "5.p1/1 p1 [B:B052,B010] p2 []",
    );
}

#[test]
fn b053_physics() {
    // Three colors: the cards are kept.
    check(
        "5.p1 p1 [B:B053] hand(B001) p2 []",
        "5.p1 x B053 1:p1{d6=B056; v B056; d6=B058; v B058; d6=B060; v B060}",
        "5.p1/1 p1 [B:B053] hand(B001,B056,B058,B060) p2 []",
    );
    // Two red ones: the whole hand is returned.
    check(
        "5.p1 p1 [B:B053] hand(B001) p2 []",
        "5.p1 x B053 1:p1{d6=B056; v B056; d6=B060; v B060; d6=B057; v B057; \
         r B001,B060,B057,B056}",
        "5.p1/1 p1 [B:B053] p2 []",
    );
}

#[test]
fn b054_astronomy() {
    // Green and blue are melded until a red card turns up. All non-purple top
    // cards are then 6s.
    check(
        "5.p1 p1 [P:B054] p2 []",
        "5.p1 x B054 1:p1{d6=B060; v B060; m B060; d6=B062; v B062; m B062; \
         d6=B056; v B056} 2:p1{a *Universe}",
        "5.p1/1 p1 [G:B060 B:B062 P:B054] hand(B056) achievements(*Universe) p2 []",
    );
    // A top 5 is too low.
    check(
        "5.p1 p1 [R:B046 P:B054] p2 []",
        "5.p1 x B054 1:p1{d6=B064; v B064}",
        "5.p1/1 p1 [R:B046 P:B054] hand(B064) p2 []",
    );
    // Without non-purple cards, none is too low.
    check(
        "5.p1 p1 [P:B054] p2 []",
        "5.p1 x B054 1:p1{d6=B056; v B056} 2:p1{a *Universe}",
        "5.p1/1 p1 [P:B054] hand(B056) achievements(*Universe) p2 []",
    );
    // Somebody else has it already.
    check(
        "5.p1 p1 [P:B054] p2 [] achievements(*Universe)",
        "5.p1 x B054 1:p1{d6=B056; v B056}",
        "5.p1/1 p1 [P:B054] hand(B056) p2 [] achievements(*Universe)",
    );
}

#[test]
fn b055_societies() {
    // Red and blue beat p1's missing cards; yellow and purple are lower than
    // p1's. p2 chooses.
    check(
        "5.p1 p1 [Y:B048 P:B055] p2 [R:B001 Y:B039 B:B012 P:B025]",
        "5.p1 x B055 1:!p2{> B012 p1.board; d5=B046}",
        "5.p1/1 p1 [Y:B048 B:B012 P:B055] p2 [R:B001 Y:B039 P:B025] hand(B046)",
    );
    // An equal value isn't higher, and higher cards need concept.
    check(
        "5.p1 p1 [B:B012 P:B055] p2 [R:B002 B:B011]",
        "5.p1 x B055",
        "5.p1/1 p1 [B:B012 P:B055] p2 [R:B002 B:B011]",
    );
}
