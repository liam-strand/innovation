use crate::check;

#[test]
fn b016_construction() {
    // p2 hands over two cards of their choice and draws a 2.
    check(
        "5.p1 p1 [R:B016] p2 [] hand(B001,B002,B003)",
        "5.p1 x B016 1:!p2{> B001,B003 p1.hand; d2=B020}",
        "5.p1/1 p1 [R:B016] hand(B001,B003) p2 [] hand(B002,B020)",
    );
    // With only one card, it goes; the 2 is drawn all the same.
    check(
        "5.p1 p1 [R:B016] p2 [] hand(B001)",
        "5.p1 x B016 1:!p2{> B001 p1.hand; d2=B020}",
        "5.p1/1 p1 [R:B016] hand(B001) p2 [] hand(B020)",
    );
    // p1 alone has five top cards.
    check(
        "5.p1 p1 [R:B016 Y:B004 G:B007 B:B010 P:B013] p2 []",
        "5.p1 x B016 1:!p2{d2=B020} 2:p1{a *Empire}",
        "5.p1/1 p1 [R:B016 Y:B004 G:B007 B:B010 P:B013] achievements(*Empire) p2 [] hand(B020)",
    );
    // Not alone.
    check(
        "5.p1 p1 [R:B016 Y:B005 G:B007 B:B011 P:B013] p2 [R:B017 Y:B004 G:B008 B:B010 P:B014]",
        "5.p1 x B016 1:!p2{d2=B020}",
        "5.p1/1 p1 [R:B016 Y:B005 G:B007 B:B011 P:B013] \
         p2 [R:B017 Y:B004 G:B008 B:B010 P:B014] hand(B020)",
    );
}

#[test]
fn b017_road_building() {
    // Two melded, the red card goes over and the green one comes back.
    check(
        "5.p1 p1 [R:B017] hand(B004,B012) p2 [R:B001 G:B007]",
        "5.p1 x B017 1:p1{m B004,B012; c yes; c p2; > B017 p2.board; m B007}",
        "5.p1/1 p1 [Y:B004 G:B007 B:B012] p2 [R:B017,B001]",
    );
    // Only one melded.
    check(
        "5.p1 p1 [R:B017] hand(B004,B012) p2 [G:B007]",
        "5.p1 x B017 1:p1{m B004; -}",
        "5.p1/1 p1 [R:B017 Y:B004] hand(B012) p2 [G:B007]",
    );
    // Two melded, but the transfer is declined.
    check(
        "5.p1 p1 [R:B017] hand(B004,B012) p2 [G:B007]",
        "5.p1 x B017 1:p1{m B004,B012; -}",
        "5.p1/1 p1 [R:B017 Y:B004 B:B012] p2 [G:B007]",
    );
    // There is no second card.
    check(
        "5.p1 p1 [R:B017] hand(B004) p2 [G:B007]",
        "5.p1 x B017 1:p1{m B004}",
        "5.p1/1 p1 [R:B017 Y:B004] p2 [G:B007]",
    );
    check(
        "5.p1 p1 [R:B017] p2 [G:B007]",
        "5.p1 x B017",
        "5.p1/1 p1 [R:B017] p2 [G:B007]",
    );
    // The top red card is now a melded one. p3 has no green card to give.
    check(
        "5.p1 p1 [R:B017] hand(B001,B002) p2 [G:B007] p3 []",
        "5.p1 x B017 1:p1{m B001,B002; c yes; c p3; > B002 p3.board}",
        "5.p1/1 p1 [R:B001,B017] p2 [G:B007] p3 [R:B002]",
    );
}

#[test]
fn b018_canal_building() {
    // All the highest cards of both, ties included.
    check(
        "5.p1 p1 [Y:B018] hand(B001,B026,B027) score(B016,B002) p2 []",
        "5.p1 x B018 1:p1{c 1; w B027,B026 <> B016}",
        "5.p1/1 p1 [Y:B018] hand(B001,B016) score(B002,B026,B027) p2 []",
    );
    // Even if one side is empty.
    check(
        "5.p1 p1 [Y:B018] hand(B001) p2 []",
        "5.p1 x B018 1:p1{c 1; w B001 <>}",
        "5.p1/1 p1 [Y:B018] score(B001) p2 []",
    );
    check(
        "5.p1 p1 [Y:B018] p2 []",
        "5.p1 x B018 1:p1{c 2; j deck 3}",
        "5.p1/1 p1 [Y:B018] p2 [] shared junk(3,3,3,3,3,3,3,3,3,3)",
    );
    check(
        "5.p1 p1 [Y:B018] p2 []",
        "5.p1 x B018 1:p1{-}",
        "5.p1/1 p1 [Y:B018] p2 []",
    );
}

#[test]
fn b019_fermenting() {
    // Health shows in three colors. Then a green card is tucked.
    check(
        "5.p1 p1 [R:B001 Y:B019 G:B007 B:B010] p2 []",
        "5.p1 x B019 1:p1{d2=B020; d2=B021; d2=B022} 2:p1{t B020}",
        "5.p1/1 p1 [R:B001 Y:B019 G:B007,B020 B:B010] hand(B021,B022) p2 []",
    );
    // Declined.
    check(
        "5.p1 p1 [Y:B019] hand(B007) p2 []",
        "5.p1 x B019 1:p1{d2=B016} 2:p1{-; j deck 2; j B019}",
        "5.p1/1 p1 [] hand(B007,B016) p2 [] shared junk(B019,2,2,2,2,2,2,2,2)",
    );
    // p2 shares, and has no green card: the deck and Fermenting are gone before
    // p1's turn, who has no green card either.
    check(
        "5.p1 p1 [Y:B019] p2 [B:B010]",
        "5.p1 x B019 1:p2{d2=B016} 1:p1{d2=B017} 2:p2{j deck 2; j B019} +p1{d1=B001}",
        "5.p1/1 p1 [] hand(B001,B017) p2 [B:B010] hand(B016) shared junk(B019,2,2,2,2,2,2,2)",
    );
}

#[test]
fn b020_currency() {
    // Three cards but two values, so two 2s.
    check(
        "5.p1 p1 [G:B020] hand(B001,B002,B016,B026) p2 []",
        "5.p1 x B020 1:p1{r B001,B002,B016; d2=B017; s B017; d2=B018; s B018}",
        "5.p1/1 p1 [G:B020] hand(B026) score(B017,B018) p2 []",
    );
    check(
        "5.p1 p1 [G:B020] hand(B001) p2 []",
        "5.p1 x B020 1:p1{-}",
        "5.p1/1 p1 [G:B020] hand(B001) p2 []",
    );
    check(
        "5.p1 p1 [G:B020] p2 []",
        "5.p1 x B020",
        "5.p1/1 p1 [G:B020] p2 []",
    );
}

#[test]
fn b021_mapmaking() {
    check(
        "5.p1 p1 [G:B021] p2 [] score(B001,B002,B016)",
        "5.p1 x B021 1:!p2{> B002 p1.score} 2:p1{d1=B004; s B004}",
        "5.p1/1 p1 [G:B021] score(B002,B004) p2 [] score(B001,B016)",
    );
    // No 1 to take.
    check(
        "5.p1 p1 [G:B021] p2 [] score(B016)",
        "5.p1 x B021",
        "5.p1/1 p1 [G:B021] p2 [] score(B016)",
    );
    // p2 shares the second effect, which looks at what was taken from p3.
    check(
        "5.p1 p1 [G:B021] p2 [G:B020] p3 [] score(B001)",
        "5.p1 x B021 1:!p3{> B001 p1.score} 2:p2{d1=B004; s B004} 2:p1{d1=B005; s B005} \
         +p1{d2=B016}",
        "5.p1/1 p1 [G:B021] hand(B016) score(B001,B005) p2 [G:B020] score(B004) p3 []",
    );
}

#[test]
fn b022_calendar() {
    check(
        "5.p1 p1 [B:B022] hand(B001) score(B002,B003) p2 []",
        "5.p1 x B022 1:p1{d3=B026; d3=B027}",
        "5.p1/1 p1 [B:B022] hand(B001,B026,B027) score(B002,B003) p2 []",
    );
    // As many isn't more.
    check(
        "5.p1 p1 [B:B022] hand(B001) score(B002) p2 []",
        "5.p1 x B022",
        "5.p1/1 p1 [B:B022] hand(B001) score(B002) p2 []",
    );
}

#[test]
fn b023_mathematics() {
    check(
        "5.p1 p1 [B:B023] hand(B016) p2 []",
        "5.p1 x B023 1:p1{r B016; d3=B026; m B026}",
        "5.p1/1 p1 [R:B026 B:B023] p2 []",
    );
    check(
        "5.p1 p1 [B:B023] hand(B016) p2 []",
        "5.p1 x B023 1:p1{-}",
        "5.p1/1 p1 [B:B023] hand(B016) p2 []",
    );
    check(
        "5.p1 p1 [B:B023] p2 []",
        "5.p1 x B023",
        "5.p1/1 p1 [B:B023] p2 []",
    );
}

#[test]
fn b024_monotheism() {
    // p1 has purple, so p2 picks between red and green, then draws and tucks.
    check(
        "5.p1 p1 [P:B024] p2 [R:B001 G:B008 P:B014]",
        "5.p1 x B024 1:!p2{> B008 p1.score; d1=B004; t B004} 2:p1{d1=B005; t B005}",
        "5.p1/1 p1 [Y:B005 P:B024] score(B008) p2 [R:B001 Y:B004 P:B014]",
    );
    // No color that p1 lacks, so nothing to draw for p2.
    check(
        "5.p1 p1 [P:B024] p2 [P:B014]",
        "5.p1 x B024 2:p1{d1=B005; t B005}",
        "5.p1/1 p1 [Y:B005 P:B024] p2 [P:B014]",
    );
    // p2 has enough authority to share instead.
    check(
        "5.p1 p1 [P:B024] p2 [P:B015]",
        "5.p1 x B024 2:p2{d1=B004; t B004} 2:p1{d1=B005; t B005} +p1{d2=B016}",
        "5.p1/1 p1 [Y:B005 P:B024] hand(B016) p2 [Y:B004 P:B015]",
    );
}

#[test]
fn b025_philosophy() {
    check(
        "5.p1 p1 [R:B001,B002 P:B025] hand(B004) p2 []",
        "5.p1 x B025 1:p1{kR<} 2:p1{s B004}",
        "5.p1/1 p1 [R<:B001,B002 P:B025] score(B004) p2 []",
    );
    check(
        "5.p1 p1 [R>:B001,B002 P:B025] hand(B004) p2 []",
        "5.p1 x B025 1:p1{-} 2:p1{-}",
        "5.p1/1 p1 [R>:B001,B002 P:B025] hand(B004) p2 []",
    );
    // Nothing that can be splayed left, and nothing to score.
    check(
        "5.p1 p1 [R<:B001,B002 P:B025] p2 []",
        "5.p1 x B025",
        "5.p1/1 p1 [R<:B001,B002 P:B025] p2 []",
    );
}
