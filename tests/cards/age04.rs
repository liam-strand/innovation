use crate::check;

#[test]
fn b036_colonialism() {
    // Red with prosperity: again. Green with prosperity: the 5s go, and again.
    // Once they're gone, another green junks nothing. No prosperity: stop.
    check(
        "5.p1 p1 [R:B036] p2 []",
        "5.p1 x B036 1:p1{d3=B027; t B027; d3=B031; t B031; j deck 5; d3=B030; t B030; \
         d3=B034; t B034}",
        "5.p1/1 p1 [R:B036,B027 G:B031,B030 P:B034] p2 [] shared junk(5,5,5,5,5,5,5,5,5,5)",
    );
    // Neither green nor prosperity.
    check(
        "5.p1 p1 [R:B036] p2 []",
        "5.p1 x B036 1:p1{d3=B032; t B032}",
        "5.p1/1 p1 [R:B036 B:B032] p2 []",
    );
}

#[test]
fn b037_gunpowder() {
    // p2 picks one of two top cards with authority; p1 then draws and scores.
    check(
        "5.p1 p1 [R:B037] p2 [R:B001 G:B009 B:B012]",
        "5.p1 x B037 1:!p2{> B009 p1.score} 2:p1{d2=B016; s B016}",
        "5.p1/1 p1 [R:B037] score(B009,B016) p2 [R:B001 B:B012]",
    );
    // Nothing to transfer, so no 2 either.
    check(
        "5.p1 p1 [R:B037] p2 [B:B012]",
        "5.p1 x B037",
        "5.p1/1 p1 [R:B037] p2 [B:B012]",
    );
    // p2 shares and benefits from the demand on p3.
    check(
        "5.p1 p1 [R:B037] p2 [R:B046] p3 [R:B001]",
        "5.p1 x B037 1:!p3{> B001 p1.score} 2:p2{d2=B016; s B016} 2:p1{d2=B017; s B017} \
         +p1{d4=B041}",
        "5.p1/1 p1 [R:B037] hand(B041) score(B001,B017) p2 [R:B046] score(B016) p3 []",
    );
}

#[test]
fn b038_anatomy() {
    check(
        "5.p1 p1 [Y:B038] p2 [R:B001 G:B021 B:B023] score(B007,B016)",
        "5.p1 x B038 1:!p2{r B016; r B023; j deck 4}",
        "5.p1/1 p1 [Y:B038] p2 [R:B001 G:B021] score(B007) shared junk(4,4,4,4,4,4,4,4,4)",
    );
    // No top card of that value, so the 4s stay.
    check(
        "5.p1 p1 [Y:B038] p2 [R:B001] score(B016)",
        "5.p1 x B038 1:!p2{r B016}",
        "5.p1/1 p1 [Y:B038] p2 [R:B001]",
    );
    // Nothing to return from the score pile.
    check(
        "5.p1 p1 [Y:B038] p2 [R:B001]",
        "5.p1 x B038",
        "5.p1/1 p1 [Y:B038] p2 [R:B001]",
    );
}

#[test]
fn b039_perspective() {
    // Yellow and blue show concept, red doesn't.
    check(
        "5.p1 p1 [R:B002 Y:B039 B:B012] hand(B001,B004,B007,B009) p2 []",
        "5.p1 x B039 1:p1{r B001; s B004,B007}",
        "5.p1/1 p1 [R:B002 Y:B039 B:B012] hand(B009) score(B004,B007) p2 []",
    );
    // Fewer cards than colors.
    check(
        "5.p1 p1 [Y:B039 B:B012] hand(B004,B007) p2 []",
        "5.p1 x B039 1:p1{r B004; s B007}",
        "5.p1/1 p1 [Y:B039 B:B012] score(B007) p2 []",
    );
    check(
        "5.p1 p1 [Y:B039] hand(B004,B007) p2 []",
        "5.p1 x B039 1:p1{-}",
        "5.p1/1 p1 [Y:B039] hand(B004,B007) p2 []",
    );
    check(
        "5.p1 p1 [Y:B039] p2 []",
        "5.p1 x B039",
        "5.p1/1 p1 [Y:B039] p2 []",
    );
}

#[test]
fn b040_invention() {
    check(
        "5.p1 p1 [R<:B001,B002 G:B040] p2 []",
        "5.p1 x B040 1:p1{kR>; d4=B041; s B041}",
        "5.p1/1 p1 [R>:B001,B002 G:B040] score(B041) p2 []",
    );
    // All five are splayed, some still left, which is enough for the card.
    check(
        "5.p1 p1 [R<:B001,B002 Y^:B004,B005 G>:B040,B007 B<:B010,B011 P<:B013,B014] p2 []",
        "5.p1 x B040 1:p1{kB>; d4=B041; s B041} 2:p1{a *Wonder}",
        "5.p1/1 p1 [R<:B001,B002 Y^:B004,B005 G>:B040,B007 B>:B010,B011 P<:B013,B014] \
         score(B041) achievements(*Wonder) p2 []",
    );
    check(
        "5.p1 p1 [R<:B001,B002 G:B040] p2 []",
        "5.p1 x B040 1:p1{-}",
        "5.p1/1 p1 [R<:B001,B002 G:B040] p2 []",
    );
    // Nothing is splayed left.
    check(
        "5.p1 p1 [R>:B001,B002 G:B040] p2 []",
        "5.p1 x B040",
        "5.p1/1 p1 [R>:B001,B002 G:B040] p2 []",
    );
}

#[test]
fn b041_navigation() {
    check(
        "5.p1 p1 [G:B041] p2 [] score(B001,B016,B026,B036)",
        "5.p1 x B041 1:!p2{> B026 p1.score}",
        "5.p1/1 p1 [G:B041] score(B026) p2 [] score(B001,B016,B036)",
    );
    check(
        "5.p1 p1 [G:B041] p2 [] score(B001,B036)",
        "5.p1 x B041",
        "5.p1/1 p1 [G:B041] p2 [] score(B001,B036)",
    );
}

#[test]
fn b042_experimentation() {
    // p2 has as much concept, so shares first; p1 gets a free draw for it.
    check(
        "5.p1 p1 [B:B042] p2 [P:B025]",
        "5.p1 x B042 1:p2{d5=B048; m B048} 1:p1{d5=B046; m B046} +p1{d5=B047}",
        "5.p1/1 p1 [R:B046 B:B042] hand(B047) p2 [Y:B048 P:B025]",
    );
}

#[test]
fn b043_printing_press() {
    check(
        "5.p1 p1 [B:B043,B012 P:B015] score(B001) p2 []",
        "5.p1 x B043 1:p1{r B001; d3=B026} 2:p1{kB>}",
        "5.p1/1 p1 [B>:B043,B012 P:B015] hand(B026) p2 []",
    );
    // Without a purple card, that's a 2.
    check(
        "5.p1 p1 [B:B043] score(B001) p2 []",
        "5.p1 x B043 1:p1{r B001; d2=B016}",
        "5.p1/1 p1 [B:B043] hand(B016) p2 []",
    );
    check(
        "5.p1 p1 [B:B043,B012] score(B001) p2 []",
        "5.p1 x B043 1:p1{-} 2:p1{-}",
        "5.p1/1 p1 [B:B043,B012] score(B001) p2 []",
    );
    // Nothing to return.
    check(
        "5.p1 p1 [B:B043,B012] p2 []",
        "5.p1 x B043 2:p1{kB>}",
        "5.p1/1 p1 [B>:B043,B012] p2 []",
    );
}

#[test]
fn b044_enterprise() {
    check(
        "5.p1 p1 [G:B008,B009 P:B044] p2 [R:B003 B:B012 P:B015]",
        "5.p1 x B044 1:!p2{> B012 p1.board; d4=B042; m B042} 2:p1{kG>}",
        "5.p1/1 p1 [G>:B008,B009 B:B012 P:B044] p2 [R:B003 B:B042 P:B015]",
    );
    // The only card with prosperity is purple.
    check(
        "5.p1 p1 [P:B044] p2 [P:B013]",
        "5.p1 x B044",
        "5.p1/1 p1 [P:B044] p2 [P:B013]",
    );
    // p2 has enough prosperity to share instead.
    check(
        "5.p1 p1 [P:B044] p2 [G:B009,B008 B:B033]",
        "5.p1 x B044 2:p2{kG>} +p1{d4=B041}",
        "5.p1/1 p1 [P:B044] hand(B041) p2 [G>:B009,B008 B:B033]",
    );
}

#[test]
fn b045_reformation() {
    // Red and, by then, yellow are splayed.
    check(
        "5.p1 p1 [R<:B016,B017 Y:B004,B005 P:B045] hand(B001,B002,B003) p2 []",
        "5.p1 x B045 1:p1{kY>} 2:p1{t B001,B002}",
        "5.p1/1 p1 [R<:B016,B017,B001,B002 Y>:B004,B005 P:B045] hand(B003) p2 []",
    );
    // Purple works too; one card is all there is to tuck for two colors.
    check(
        "5.p1 p1 [R<:B016,B017 P:B045,B013] hand(B001) p2 []",
        "5.p1 x B045 1:p1{kP>} 2:p1{t B001}",
        "5.p1/1 p1 [R<:B016,B017,B001 P>:B045,B013] p2 []",
    );
    check(
        "5.p1 p1 [R<:B016,B017 Y:B004,B005 P:B045] hand(B001) p2 []",
        "5.p1 x B045 1:p1{-} 2:p1{-}",
        "5.p1/1 p1 [R<:B016,B017 Y:B004,B005 P:B045] hand(B001) p2 []",
    );
    // Nothing is splayed, so there is nothing to tuck for.
    check(
        "5.p1 p1 [Y:B004,B005 P:B045] hand(B001) p2 []",
        "5.p1 x B045 1:p1{-}",
        "5.p1/1 p1 [Y:B004,B005 P:B045] hand(B001) p2 []",
    );
}
