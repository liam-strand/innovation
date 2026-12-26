use crate::check;
use crate::common::{from, ok};
use innovation::Viewer;

#[test]
fn b056_industrialization() {
    // Nobody has efficiency, so nobody has the most of it.
    check(
        "5.p1 p1 [R:B056] p2 []",
        "5.p1 x B056 1:p1{d6=B057; t B057; d6=B059; t B059; d6=B065; t B065} 2:p1{kR>}",
        "5.p1/1 p1 [R>:B056,B057 Y:B059 P:B065] p2 []",
    );
    // p1 alone has efficiency. The second effect still happens without the card.
    check(
        "5.p1 p1 [R:B056 G:B070 P:B055,B054] p2 []",
        "5.p1 x B056 1:p1{d6=B057; t B057; d6=B060; t B060; d6=B062; t B062; r B056} \
         2:p1{kP>}",
        "5.p1/1 p1 [R:B057 G:B070,B060 B:B062 P>:B055,B054] p2 []",
    );
    // A tie for the most isn't enough, and the splay can be declined.
    check(
        "5.p1 p1 [R:B056 G:B070] p2 [P:B074]",
        "5.p1 x B056 1:p1{d6=B057; t B057; d6=B059; t B059; d6=B065; t B065} 2:p1{-}",
        "5.p1/1 p1 [R:B056,B057 Y:B059 G:B070 P:B065] p2 [P:B074]",
    );
}

#[test]
fn b057_machine_tools() {
    check(
        "5.p1 p1 [R:B057] score(B004,B026) p2 []",
        "5.p1 x B057 1:p1{d3=B028; s B028}",
        "5.p1/1 p1 [R:B057] score(B004,B026,B028) p2 []",
    );
    // p2 shares and goes by their own score. p1 has none, so draws a 1.
    check(
        "5.p1 p1 [R:B057] p2 [R:B086] score(B046)",
        "5.p1 x B057 1:p2{d5=B047; s B047} 1:p1{d1=B001; s B001} +p1{d6=B060}",
        "5.p1/1 p1 [R:B057] hand(B060) score(B001) p2 [R:B086] score(B046,B047)",
    );
}

#[test]
fn b058_canning() {
    // Blue has industry on top. The tucked green card isn't a top card.
    check(
        "5.p1 p1 [R:B027 Y:B058 G:B007 B:B052] p2 []",
        "5.p1 x B058 1:p1{c yes; d6=B060; t B060; s B027,B007}",
        "5.p1/1 p1 [Y:B058 G:B060 B:B052] score(B007,B027) p2 []",
    );
    // A card tucked into an empty color is a top card, so it gets scored.
    check(
        "5.p1 p1 [Y:B058] p2 []",
        "5.p1 x B058 1:p1{c yes; d6=B062; t B062; s B062}",
        "5.p1/1 p1 [Y:B058] score(B062) p2 []",
    );
    check(
        "5.p1 p1 [Y:B058] p2 []",
        "5.p1 x B058 1:p1{c yes; d6=B059; t B059} 2:p1{kY>}",
        "5.p1/1 p1 [Y>:B058,B059] p2 []",
    );
    // Without tucking, nothing is scored.
    check(
        "5.p1 p1 [R:B027 Y:B058] p2 []",
        "5.p1 x B058 1:p1{-}",
        "5.p1/1 p1 [R:B027 Y:B058] p2 []",
    );
}

#[test]
fn b059_vaccination() {
    // p2 picks a 3, so both 3s go back and the 2 stays.
    check(
        "5.p1 p1 [Y:B059] p2 [] score(B016,B026,B027)",
        "5.p1 x B059 1:!p2{r B026,B027; d6=B060; m B060} 2:p1{d7=B066; m B066}",
        "5.p1/1 p1 [R:B066 Y:B059] p2 [G:B060] score(B016)",
    );
    check(
        "5.p1 p1 [Y:B059] p2 []",
        "5.p1 x B059",
        "5.p1/1 p1 [Y:B059] p2 []",
    );
    // p3 has the health to share the second effect.
    check(
        "5.p1 p1 [Y:B059] p2 [] score(B016) p3 [Y:B004]",
        "5.p1 x B059 1:!p2{r B016; d6=B060; m B060} 2:p3{d7=B066; m B066} \
         2:p1{d7=B067; m B067} +p1{d7=B068}",
        "5.p1/1 p1 [R:B067 Y:B059] hand(B068) p2 [G:B060] p3 [R:B066 Y:B004]",
    );
}

#[test]
fn b060_classification() {
    check(
        "5.p1 p1 [G:B060] hand(B001,B004) p2 [] hand(B002,B007)",
        "5.p1 x B060 1:p1{v B001; > B002 p1.hand; m B002,B001}",
        "5.p1/1 p1 [R:B001,B002 G:B060] hand(B004) p2 [] hand(B007)",
    );
    // Every opponent hands theirs over.
    check(
        "5.p1 p1 [G:B060] hand(B001) p2 [] hand(B002,B009) p3 [] hand(B003)",
        "5.p1 x B060 1:p1{v B001; > B003,B002 p1.hand; m B003,B001,B002}",
        "5.p1/1 p1 [R:B002,B001,B003 G:B060] p2 [] hand(B009) p3 []",
    );
    // Nobody else has any.
    check(
        "5.p1 p1 [G:B060] hand(B004) p2 [] hand(B007)",
        "5.p1 x B060 1:p1{v B004; m B004}",
        "5.p1/1 p1 [Y:B004 G:B060] p2 [] hand(B007)",
    );
    // Nothing to reveal.
    check(
        "5.p1 p1 [G:B060] p2 [] hand(B007)",
        "5.p1 x B060",
        "5.p1/1 p1 [G:B060] p2 [] hand(B007)",
    );
}

#[test]
fn b060_classification_log_says_whose_cards_went() {
    // Someone who saw only the backs couldn't tell which hand a card left.
    let log = from(
        "5.p1 p1 [G:B060] hand(B001) p2 [] hand(B002,B009) p3 [] hand(B003)",
        "5.p1 x B060 1:p1{v B001; > B003,B002 p1.hand; m B003,B001,B002}",
    );
    let written = ok(&log).game.record(Viewer::Public).to_string();
    assert!(
        written.contains("> 1@p3.hand,1@p2.hand p1.hand"),
        "{written}"
    );
}

#[test]
fn b061_metric_system() {
    check(
        "5.p1 p1 [R:B001,B002 G>:B061,B007] p2 []",
        "5.p1 x B061 1:p1{kR>}",
        "5.p1/1 p1 [R>:B001,B002 G>:B061,B007] p2 []",
    );
    // Green isn't splayed yet when the first effect looks.
    check(
        "5.p1 p1 [R:B001,B002 G:B061,B007] p2 []",
        "5.p1 x B061 2:p1{kG>}",
        "5.p1/1 p1 [R:B001,B002 G>:B061,B007] p2 []",
    );
    // Splayed, but not to the right.
    check(
        "5.p1 p1 [R:B001,B002 G<:B061,B007] p2 []",
        "5.p1 x B061 2:p1{kG>}",
        "5.p1/1 p1 [R:B001,B002 G>:B061,B007] p2 []",
    );
    check(
        "5.p1 p1 [R:B001,B002 G>:B061,B007] p2 []",
        "5.p1 x B061 1:p1{-}",
        "5.p1/1 p1 [R:B001,B002 G>:B061,B007] p2 []",
    );
}

#[test]
fn b062_atomic_theory() {
    check(
        "5.p1 p1 [B:B062,B012] p2 []",
        "5.p1 x B062 1:p1{kB>} 2:p1{d7=B066; m B066}",
        "5.p1/1 p1 [R:B066 B>:B062,B012] p2 []",
    );
    check(
        "5.p1 p1 [B:B062,B012] p2 []",
        "5.p1 x B062 1:p1{-} 2:p1{d7=B073; m B073}",
        "5.p1/1 p1 [B:B073,B062,B012] p2 []",
    );
}

#[test]
fn b063_encyclopedia() {
    check(
        "5.p1 p1 [B:B063] score(B016,B026,B027) p2 [] shared available(4,5,6,7,8)",
        "5.p1 x B063 1:p1{c 3; c yes; m B026,B027} 2:p1{j 6}",
        "5.p1/1 p1 [R:B027,B026 B:B063] score(B016) p2 [] shared available(4,5,7,8) junk(6)",
    );
    // Both effects are optional.
    check(
        "5.p1 p1 [B:B063] score(B016,B026) p2 [] shared available(5)",
        "5.p1 x B063 1:p1{c 2; -} 2:p1{-}",
        "5.p1/1 p1 [B:B063] score(B016,B026) p2 [] shared available(5)",
    );
    // Nothing to meld, and no achievement of those values.
    check(
        "5.p1 p1 [B:B063] p2 [] shared available(4,8)",
        "5.p1 x B063",
        "5.p1/1 p1 [B:B063] p2 [] shared available(4,8)",
    );
}

#[test]
fn b064_democracy() {
    check(
        "5.p1 p1 [P:B064] hand(B001,B004) p2 []",
        "5.p1 x B064 1:p1{r B001; d8=B076; s B076}",
        "5.p1/1 p1 [P:B064] hand(B004) score(B076) p2 []",
    );
    check(
        "5.p1 p1 [P:B064] hand(B001) p2 []",
        "5.p1 x B064 1:p1{-}",
        "5.p1/1 p1 [P:B064] hand(B001) p2 []",
    );
    // p2 and p3 share. p3 only ties p2; p1 beats them both.
    check(
        "5.p1 p1 [P:B064] hand(B003,B004) p2 [B:B062] hand(B001) p3 [B:B012] hand(B002)",
        "5.p1 x B064 1:p2{r B001; d8=B076; s B076} 1:p3{r B002} \
         1:p1{r B003,B004; d8=B077; s B077} +p1{d6=B060}",
        "5.p1/1 p1 [P:B064] hand(B060) score(B077) p2 [B:B062] score(B076) p3 [B:B012]",
    );
}

#[test]
fn b065_emancipation() {
    check(
        "5.p1 p1 [R:B001,B002 P:B065] p2 [] hand(B007,B009)",
        "5.p1 x B065 1:!p2{> B007 p1.score; d6=B057} 2:p1{kR>}",
        "5.p1/1 p1 [R>:B001,B002 P:B065] score(B007) p2 [] hand(B009,B057)",
    );
    // Nothing to transfer, so no draw.
    check(
        "5.p1 p1 [R:B001,B002 P:B065] p2 []",
        "5.p1 x B065 2:p1{-}",
        "5.p1/1 p1 [R:B001,B002 P:B065] p2 []",
    );
    // p2 has the industry to share, and so escapes the demand.
    check(
        "5.p1 p1 [P:B065] p2 [R:B046,B001] hand(B007)",
        "5.p1 x B065 2:p2{kR>} +p1{d6=B057}",
        "5.p1/1 p1 [P:B065] hand(B057) p2 [R>:B046,B001] hand(B007)",
    );
}
