use crate::check;

#[test]
fn b026_engineering() {
    // One top card with authority per color goes; what was beneath B001 stays.
    check(
        "5.p1 p1 [R:B026,B016 Y:B006 P:B015] p2 [R:B001,B002 Y:B004 G:B009 B:B012]",
        "5.p1 x B026 1:!p2{> B001,B009 p1.score} 2:p1{kR<}",
        "5.p1/1 p1 [R<:B026,B016 Y:B006 P:B015] score(B001,B009) p2 [R:B002 Y:B004 B:B012]",
    );
    // Nothing to transfer. Declining the splay.
    check(
        "5.p1 p1 [R:B026,B016] p2 [Y:B004]",
        "5.p1 x B026 2:p1{-}",
        "5.p1/1 p1 [R:B026,B016] p2 [Y:B004]",
    );
    // p2 has as much authority, so shares the splay instead.
    check(
        "5.p1 p1 [R:B026] p2 [R:B002,B001]",
        "5.p1 x B026 2:p2{kR<} +p1{d3=B027}",
        "5.p1/1 p1 [R:B026] hand(B027) p2 [R<:B002,B001]",
    );
}

#[test]
fn b027_optics() {
    // Compass has prosperity.
    check(
        "5.p1 p1 [R:B027] p2 []",
        "5.p1 x B027 1:p1{d3=B030; m B030; d4=B036; s B036}",
        "5.p1/1 p1 [R:B027 G:B030] score(B036) p2 []",
    );
    // Engineering hasn't. Both opponents have fewer points; p1 picks p3.
    check(
        "5.p1 p1 [R:B027] score(B001,B016) p2 [] score(B004) p3 []",
        "5.p1 x B027 1:p1{d3=B026; m B026; c p3; > B016 p3.score}",
        "5.p1/1 p1 [R:B026,B027] score(B001) p2 [] score(B004) p3 [] score(B016)",
    );
    // Nobody has fewer points: a tie isn't fewer.
    check(
        "5.p1 p1 [R:B027] score(B001) p2 [] score(B004) p3 [] score(B016)",
        "5.p1 x B027 1:p1{d3=B026; m B026}",
        "5.p1/1 p1 [R:B026,B027] score(B001) p2 [] score(B004) p3 [] score(B016)",
    );
}

#[test]
fn b028_machinery() {
    check(
        "5.p1 p1 [Y:B028] hand(B002,B026,B027) p2 [] hand(B001,B012)",
        "5.p1 x B028 1:!p2{w B012,B001 <> B026,B027} 2:p1{s B001}",
        "5.p1/1 p1 [Y:B028] hand(B002,B012) score(B001) p2 [] hand(B026,B027)",
    );
    check(
        "5.p1 p1 [R:B001,B002 Y:B028] p2 []",
        "5.p1 x B028 3:p1{kR<}",
        "5.p1/1 p1 [R<:B001,B002 Y:B028] p2 []",
    );
}

#[test]
fn b029_medicine() {
    check(
        "5.p1 p1 [Y:B029] score(B002,B026) p2 [] score(B001,B004,B016) shared available(3,4,5)",
        "5.p1 x B029 1:!p2{w B016 <> B002} 2:p1{j 4}",
        "5.p1/1 p1 [Y:B029] score(B016,B026) p2 [] score(B001,B002,B004) shared available(3,5) junk(4)",
    );
    // The card p1 receives is lower than p1's own lowest, but isn't handed back.
    check(
        "5.p1 p1 [Y:B029] score(B026) p2 [] score(B001) shared available(3)",
        "5.p1 x B029 1:!p2{w B001 <> B026} 2:p1{j 3}",
        "5.p1/1 p1 [Y:B029] score(B001) p2 [] score(B026) shared junk(3)",
    );
    // Half an exchange still happens. No 3 or 4 to junk.
    check(
        "5.p1 p1 [Y:B029] score(B001,B026) p2 [] shared available(5)",
        "5.p1 x B029 1:!p2{w <> B001}",
        "5.p1/1 p1 [Y:B029] score(B026) p2 [] score(B001) shared available(5)",
    );
}

#[test]
fn b030_compass() {
    check(
        "5.p1 p1 [R:B001 G:B030 P:B015] p2 [Y:B004 G:B009 B:B012]",
        "5.p1 x B030 1:!p2{> B004 p1.board; m B015}",
        "5.p1/1 p1 [R:B001 Y:B004 G:B030] p2 [G:B009 B:B012 P:B015]",
    );
    // A green card doesn't count, but p2 still melds.
    check(
        "5.p1 p1 [R:B001 G:B030] p2 [G:B007]",
        "5.p1 x B030 1:!p2{m B001}",
        "5.p1/1 p1 [G:B030] p2 [R:B001 G:B007]",
    );
    // All of p1's top cards have health.
    check(
        "5.p1 p1 [G:B030] p2 [Y:B004]",
        "5.p1 x B030 1:!p2{> B004 p1.board}",
        "5.p1/1 p1 [Y:B004 G:B030] p2 []",
    );
}

#[test]
fn b031_paper() {
    // Green and blue are splayed left, red is splayed right: two 4s.
    check(
        "5.p1 p1 [R>:B001,B002 Y:B004 G:B031,B008 B<:B012,B010] p2 []",
        "5.p1 x B031 1:p1{kG<} 2:p1{s B004; d4=B036; d4=B037}",
        "5.p1/1 p1 [R>:B001,B002 G<:B031,B008 B<:B012,B010] hand(B036,B037) score(B004) p2 []",
    );
    // Declined, and nothing with health to score, so no draw.
    check(
        "5.p1 p1 [G<:B031,B008 B:B012,B011] p2 []",
        "5.p1 x B031 1:p1{-}",
        "5.p1/1 p1 [G<:B031,B008 B:B012,B011] p2 []",
    );
    // Scoring leaves one yellow card, which is no longer splayed.
    check(
        "5.p1 p1 [Y<:B004,B006 G:B031] p2 []",
        "5.p1 x B031 2:p1{s B004}",
        "5.p1/1 p1 [Y:B006 G:B031] score(B004) p2 []",
    );
}

#[test]
fn b032_alchemy() {
    // Red and blue have authority. One of the 4s is red.
    check(
        "5.p1 p1 [R:B001 Y:B004 B:B032] hand(B007) p2 []",
        "5.p1 x B032 1:p1{d4=B038; v B038; d4=B036; v B036; r B007,B036,B038}",
        "5.p1/1 p1 [R:B001 Y:B004 B:B032] p2 []",
    );
    // No red card, so the hand is there to meld and score from.
    check(
        "5.p1 p1 [B:B032] hand(B007) p2 []",
        "5.p1 x B032 1:p1{d4=B038; v B038} 2:p1{m B038; s B007}",
        "5.p1/1 p1 [Y:B038 B:B032] score(B007) p2 []",
    );
}

#[test]
fn b033_translation() {
    // The Wheel has no prosperity.
    check(
        "5.p1 p1 [B:B033] score(B009,B044) p2 []",
        "5.p1 x B033 1:p1{c yes; m B044,B009}",
        "5.p1/1 p1 [G:B009 B:B033 P:B044] p2 []",
    );
    // Every top card has prosperity; the covered one needn't.
    check(
        "5.p1 p1 [B:B033] score(B008,B041,B044) p2 []",
        "5.p1 x B033 1:p1{c yes; m B008,B041,B044} 2:p1{a *World}",
        "5.p1/1 p1 [G:B041,B008 B:B033 P:B044] achievements(*World) p2 []",
    );
    // Declining to meld.
    check(
        "5.p1 p1 [B:B033,B012] score(B004) p2 []",
        "5.p1 x B033 1:p1{-} 2:p1{a *World}",
        "5.p1/1 p1 [B:B033,B012] score(B004) achievements(*World) p2 []",
    );
}

#[test]
fn b034_education() {
    // The highest left is a 2, so draw a 4.
    check(
        "5.p1 p1 [P:B034] score(B001,B016,B036) p2 []",
        "5.p1 x B034 1:p1{r B036; d4=B037}",
        "5.p1/1 p1 [P:B034] hand(B037) score(B001,B016) p2 []",
    );
    // A tie for highest: the other 3 remains, so draw a 5.
    check(
        "5.p1 p1 [P:B034] score(B026,B027) p2 []",
        "5.p1 x B034 1:p1{r B027; d5=B046}",
        "5.p1/1 p1 [P:B034] hand(B046) score(B026) p2 []",
    );
    // Nothing left is worth 0.
    check(
        "5.p1 p1 [P:B034] score(B036) p2 []",
        "5.p1 x B034 1:p1{r B036; d2=B016}",
        "5.p1/1 p1 [P:B034] hand(B016) p2 []",
    );
    check(
        "5.p1 p1 [P:B034] score(B036) p2 []",
        "5.p1 x B034 1:p1{-}",
        "5.p1/1 p1 [P:B034] score(B036) p2 []",
    );
    // Nothing to return.
    check(
        "5.p1 p1 [P:B034] p2 []",
        "5.p1 x B034",
        "5.p1/1 p1 [P:B034] p2 []",
    );
}

#[test]
fn b035_feudalism() {
    check(
        "5.p1 p1 [P:B035] p2 [] hand(B001,B012) achievements(*World)",
        "5.p1 x B035 1:!p2{> B001 p1.hand; j *Monument,*Empire,*Wonder,*Universe}",
        "5.p1/1 p1 [P:B035] hand(B001) p2 [] hand(B012) achievements(*World) \
         shared junk(*Monument,*Empire,*Wonder,*Universe)",
    );
    check(
        "5.p1 p1 [P:B035,B013] p2 [] hand(B012)",
        "5.p1 x B035 2:p1{kP<; d3=B026}",
        "5.p1/1 p1 [P<:B035,B013] hand(B026) p2 [] hand(B012)",
    );
}
